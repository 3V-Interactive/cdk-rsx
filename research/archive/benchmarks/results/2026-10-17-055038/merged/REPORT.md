# cdk-rsx collection API benchmark — 2026-10-17 05:54:28 UTC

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

**Hash partition probe:** insert_partition_boundary_probe inserts key100123 at every size; independently selected to split a local hash leaf only at100000 in this fixture

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 323,663 | 238,151 | 10,114.47 | 7,442.22 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 178,817 | 93,305 | 178,817 | 93,305 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 95,169 | 10,279 | 95,169 | 10,279 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 171,586 | 86,696 | 5,362.06 | 2,709.25 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 97,091 | 12,201 | 97,091 | 12,201 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 95,397 | 10,507 | 95,397 | 10,507 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 95,051 | 10,161 | 95,051 | 10,161 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 122,948 | 38,058 | 2,410.75 | 746.24 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 147,828 | 62,938 | 1,478.28 | 629.38 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 122,941 | 38,051 | 2,410.61 | 746.10 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 147,821 | 62,931 | 1,478.21 | 629.31 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 122,970 | 38,080 | 2,411.18 | 746.67 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 147,850 | 62,960 | 1,478.50 | 629.60 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 95,915 | 11,025 | 95,915 | 11,025 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,543 | 27,653 | 3,516.97 | 864.16 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 146,161 | 61,271 | 1,461.61 | 612.71 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,006 | 27,116 | 3,500.19 | 847.38 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,065 | 17,175 | 3,189.53 | 536.72 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 96,831 | 11,941 | 96,831 | 11,941 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 96,546 | 11,656 | 96,546 | 11,656 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 145,815 | 60,925 | 1,458.15 | 609.25 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 111,962 | 27,072 | 3,498.81 | 846 |
| append-log | retained | 100 | len | 1 / call | 1 | 95,060 | 10,170 | 95,060 | 10,170 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 95,169 | 10,279 | 95,169 | 10,279 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 659,240 | 573,848 | 6,592.40 | 5,738.48 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 216,110 | 130,598 | 2,161.10 | 1,305.98 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,287 | 102,775 | 5,883.97 | 3,211.72 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,172 | 9,660 | 95,172 | 9,660 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,443 | 92,931 | 178,443 | 92,931 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 94,770 | 9,880 | 94,770 | 9,880 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 101,718 | 16,828 | 3,178.69 | 525.88 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,281 | 13,391 | 12,285.12 | 1,673.88 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 484,950 | 399,438 | 15,154.69 | 12,482.44 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 348,679 | 263,167 | 348,679 | 263,167 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 95,169 | 10,279 | 95,169 | 10,279 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,702 | 262,812 | 10,865.69 | 8,212.88 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,453 | 92,563 | 177,453 | 92,563 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,397 | 10,507 | 95,397 | 10,507 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 95,171 | 10,281 | 95,171 | 10,281 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,737,370 | 2,652,480 | 547.36 | 530.39 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,377,090 | 5,292,200 | 537.71 | 529.22 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,737,363 | 2,652,473 | 547.36 | 530.39 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,377,083 | 5,292,193 | 537.71 | 529.22 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,737,392 | 2,652,502 | 547.37 | 530.39 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,377,112 | 5,292,222 | 537.71 | 529.22 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 95,915 | 11,025 | 95,915 | 11,025 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 192,905 | 108,015 | 6,028.28 | 3,375.47 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,286,323 | 5,201,433 | 528.63 | 520.14 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,006 | 27,116 | 3,500.19 | 847.38 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,340 | 97,450 | 5,698.12 | 3,045.31 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,193 | 92,303 | 177,193 | 92,303 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 176,908 | 92,018 | 176,908 | 92,018 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,177,077 | 5,092,187 | 517.71 | 509.22 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,324 | 107,434 | 6,010.12 | 3,357.31 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 95,180 | 10,290 | 95,180 | 10,290 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 95,169 | 10,279 | 95,169 | 10,279 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,633,004 | 50,925,286 | 5,263.30 | 5,092.53 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 270,361 | 184,849 | 1,056.10 | 722.07 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,268 | 105,756 | 5,977.12 | 3,304.88 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,172 | 9,660 | 95,172 | 9,660 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,443 | 92,931 | 178,443 | 92,931 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 94,770 | 9,880 | 94,770 | 9,880 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 181,993 | 97,103 | 5,687.28 | 3,034.47 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,281 | 93,391 | 22,285.12 | 11,673.88 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 645,350 | 559,838 | 20,167.19 | 17,494.94 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 338,817 | 253,305 | 338,817 | 253,305 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 95,169 | 10,279 | 95,169 | 10,279 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,398,562 | 1,313,672 | 43,705.06 | 41,052.25 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,815 | 172,925 | 257,815 | 172,925 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,397 | 10,507 | 95,397 | 10,507 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 95,171 | 10,281 | 95,171 | 10,281 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,260,496 | 26,175,606 | 525.20 | 523.50 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,502,924 | 52,418,034 | 525.03 | 524.18 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,260,489 | 26,175,599 | 525.20 | 523.50 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,502,917 | 52,418,027 | 525.03 | 524.18 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,260,518 | 26,175,628 | 525.20 | 523.50 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,502,946 | 52,418,056 | 525.03 | 524.18 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 95,915 | 11,025 | 95,915 | 11,025 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,267 | 188,377 | 8,539.59 | 5,886.78 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,602,157 | 51,517,267 | 516.02 | 515.17 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,006 | 27,116 | 3,500.19 | 847.38 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,261 | 177,371 | 8,195.66 | 5,542.84 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,555 | 172,665 | 257,555 | 172,665 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,270 | 172,380 | 257,270 | 172,380 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,502,911 | 50,418,021 | 505.03 | 504.18 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,686 | 187,796 | 8,521.44 | 5,868.62 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 95,180 | 10,290 | 95,180 | 10,290 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 95,169 | 10,279 | 95,169 | 10,279 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 556,422,672 | 539,687,370 | 5,564.23 | 5,396.87 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 353,737 | 268,225 | 1,381.79 | 1,047.75 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 271,690 | 186,178 | 8,490.31 | 5,818.06 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,172 | 9,660 | 95,172 | 9,660 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,443 | 92,931 | 178,443 | 92,931 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 94,770 | 9,880 | 94,770 | 9,880 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 261,914 | 177,024 | 8,184.81 | 5,532 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,281 | 93,391 | 22,285.12 | 11,673.88 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,789 | 392,941 | 14,962.16 | 12,279.41 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 339,578 | 253,844 | 339,578 | 253,844 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 95,924 | 10,812 | 95,924 | 10,812 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,179 | 166,953 | 7,880.59 | 5,217.28 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 177,774 | 92,662 | 177,774 | 92,662 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 96,152 | 11,040 | 96,152 | 11,040 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 95,917 | 10,805 | 95,917 | 10,805 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 208,743 | 123,631 | 4,093 | 2,424.14 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 238,631 | 153,519 | 2,386.31 | 1,535.19 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,736 | 123,624 | 4,092.86 | 2,424 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,624 | 153,512 | 2,386.24 | 1,535.12 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,761 | 123,640 | 4,093.35 | 2,424.31 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,649 | 153,528 | 2,386.49 | 1,535.28 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 176,807 | 91,581 | 176,807 | 91,581 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,587 | 111,361 | 6,143.34 | 3,480.03 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 237,189 | 151,963 | 2,371.89 | 1,519.63 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,138 | 110,912 | 6,129.31 | 3,466 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,613 | 99,393 | 5,769.16 | 3,106.03 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 177,410 | 92,298 | 177,410 | 92,298 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 177,350 | 92,124 | 177,350 | 92,124 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,618 | 151,506 | 2,366.18 | 1,515.06 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,006 | 110,780 | 6,125.19 | 3,461.88 |
| append-log | stable | 100 | len | 1 / call | 1 | 95,926 | 10,814 | 95,926 | 10,814 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 95,924 | 10,812 | 95,924 | 10,812 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 794,399 | 708,671 | 7,943.99 | 7,086.71 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 373,400 | 287,666 | 3,734 | 2,876.66 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,112 | 262,378 | 10,878.50 | 8,199.31 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 96,114 | 10,380 | 96,114 | 10,380 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,204 | 253,470 | 339,204 | 253,470 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 95,750 | 10,524 | 95,750 | 10,524 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,266 | 99,046 | 5,758.31 | 3,095.19 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,104 | 93,891 | 22,388 | 11,736.38 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 639,849 | 554,001 | 19,995.28 | 17,312.53 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 508,467 | 422,619 | 508,467 | 422,619 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 96,149 | 10,923 | 96,149 | 10,923 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,636 | 259,410 | 10,769.88 | 8,106.56 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,273 | 93,047 | 178,273 | 93,047 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,377 | 11,151 | 96,377 | 11,151 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 96,151 | 10,925 | 96,151 | 10,925 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,324,638 | 3,239,412 | 664.79 | 647.75 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,390,526 | 6,305,300 | 639.05 | 630.53 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,324,631 | 3,239,405 | 664.79 | 647.75 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,390,519 | 6,305,293 | 639.05 | 630.53 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,324,435 | 3,239,323 | 664.75 | 647.74 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,390,323 | 6,305,211 | 639.03 | 630.52 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,807 | 91,581 | 176,807 | 91,581 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 276,861 | 191,635 | 8,651.91 | 5,988.59 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,299,759 | 6,214,533 | 629.98 | 621.45 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,138 | 110,912 | 6,129.31 | 3,466 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,325 | 179,099 | 8,260.16 | 5,596.84 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 177,909 | 92,683 | 177,909 | 92,683 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,624 | 92,398 | 177,624 | 92,398 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,190,513 | 6,105,287 | 619.05 | 610.53 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,280 | 191,054 | 8,633.75 | 5,970.44 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 96,160 | 10,934 | 96,160 | 10,934 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 96,149 | 10,923 | 96,149 | 10,923 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,739,926 | 51,025,148 | 5,273.99 | 5,102.51 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 423,261 | 337,413 | 1,653.36 | 1,318.02 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 350,818 | 264,970 | 10,963.06 | 8,280.31 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 96,339 | 10,491 | 96,339 | 10,491 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,429 | 253,581 | 339,429 | 253,581 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 95,750 | 10,524 | 95,750 | 10,524 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 263,978 | 178,752 | 8,249.31 | 5,586 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,219 | 94,107 | 22,402.38 | 11,763.38 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,161 | 554,313 | 20,005.03 | 17,322.28 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 419,803 | 333,955 | 419,803 | 333,955 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 96,149 | 10,923 | 96,149 | 10,923 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,856 | 827,630 | 28,526.75 | 25,863.44 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,547 | 173,321 | 258,547 | 173,321 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,377 | 11,151 | 96,377 | 11,151 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 96,151 | 10,925 | 96,151 | 10,925 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,403,948 | 31,318,722 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,628,816 | 62,543,590 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,403,941 | 31,318,715 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,628,809 | 62,543,583 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,403,745 | 31,318,633 | 628.06 | 626.36 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,628,613 | 62,543,501 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,807 | 91,581 | 176,807 | 91,581 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,135 | 191,909 | 8,660.47 | 5,997.16 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,728,049 | 61,642,823 | 617.28 | 616.43 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,138 | 110,912 | 6,129.31 | 3,466 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,094 | 178,868 | 8,252.94 | 5,589.62 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,183 | 172,957 | 258,183 | 172,957 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 257,898 | 172,672 | 257,898 | 172,672 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,628,803 | 60,543,577 | 606.29 | 605.44 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,554 | 191,328 | 8,642.31 | 5,979 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 96,160 | 10,934 | 96,160 | 10,934 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 96,149 | 10,923 | 96,149 | 10,923 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 565,536,107 | 548,731,089 | 5,655.36 | 5,487.31 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 505,933 | 420,085 | 1,976.30 | 1,640.96 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,152 | 345,304 | 13,473.50 | 10,790.75 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 96,339 | 10,491 | 96,339 | 10,491 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,429 | 253,581 | 339,429 | 253,581 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 95,750 | 10,524 | 95,750 | 10,524 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 263,747 | 178,521 | 8,242.09 | 5,578.78 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,219 | 94,107 | 22,402.38 | 11,763.38 |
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
| blob | stable | 100 | append_byte | 1 / byte | 1 | 342,999 | 257,378 | 342,999 | 257,378 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,470 | 465,470 | 34.47 | 29.09 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 94,453 | 9,195 | 94,453 | 9,195 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 95,636 | 10,599 | 95,636 | 10,599 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 199,840 | 114,316 | 1,998.40 | 1,143.16 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 187,936 | 102,412 | 1,879.36 | 1,024.12 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 183,932 | 98,408 | 2,873.94 | 1,537.62 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 97,476 | 12,325 | 97,476 | 12,325 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 184,671 | 99,136 | 3,693.42 | 1,982.72 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 96,296 | 11,145 | 96,296 | 11,145 |
| blob | stable | 100 | finish | 1 / call | 1 | 175,877 | 90,619 | 175,877 | 90,619 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 94,642 | 9,270 | 94,642 | 9,270 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 96,200 | 11,049 | 96,200 | 11,049 |
| blob | stable | 100 | len | 1 / call | 1 | 96,208 | 11,057 | 96,208 | 11,057 |
| blob | stable | 100 | populate | 100 / byte | 1 | 375,337 | 289,492 | 3,753.37 | 2,894.92 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,212 | 97,694 | 11,450.75 | 6,105.88 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 96,605 | 11,454 | 96,605 | 11,454 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 183,883 | 98,359 | 2,873.17 | 1,536.86 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 184,333 | 98,701 | 1,843.33 | 987.01 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 183,590 | 98,072 | 3,671.80 | 1,961.44 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 97,274 | 12,123 | 97,274 | 12,123 |
| blob | stable | 100 | stats | 1 / call | 1 | 96,133 | 10,982 | 96,133 | 10,982 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 343,703 | 257,720 | 343,703 | 257,720 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 551,453 | 465,470 | 34.47 | 29.09 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 95,174 | 9,548 | 95,174 | 9,548 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 96,357 | 10,952 | 96,357 | 10,952 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,783 | 213,259 | 29.88 | 21.33 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,633 | 210,109 | 29.56 | 21.01 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 183,921 | 98,397 | 2,873.77 | 1,537.45 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 97,476 | 12,325 | 97,476 | 12,325 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,410 | 99,886 | 1,448.52 | 780.36 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 96,296 | 11,145 | 96,296 | 11,145 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 176,598 | 90,972 | 176,598 | 90,972 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 94,642 | 9,270 | 94,642 | 9,270 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 96,200 | 11,049 | 96,200 | 11,049 |
| blob | stable | 10,000 | len | 1 / call | 1 | 96,208 | 11,057 | 96,208 | 11,057 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 385,371 | 299,261 | 38.54 | 29.93 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,201 | 97,683 | 11,450.06 | 6,105.19 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 96,605 | 11,454 | 96,605 | 11,454 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 183,872 | 98,348 | 2,873 | 1,536.69 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 297,950 | 212,308 | 29.80 | 21.23 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 184,377 | 98,859 | 1,440.45 | 772.34 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 97,265 | 12,114 | 97,265 | 12,114 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 96,133 | 10,982 | 96,133 | 10,982 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,739 | 337,740 | 423,739 | 337,740 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,641 | 628,642 | 44.67 | 39.29 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 95,174 | 9,548 | 95,174 | 9,548 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 96,357 | 10,952 | 96,357 | 10,952 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,412,795 | 1,327,029 | 14.13 | 13.27 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,538,831 | 1,453,065 | 15.39 | 14.53 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 184,406 | 98,640 | 2,881.34 | 1,541.25 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,739 | 12,439 | 97,739 | 12,439 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 265,463 | 179,789 | 2,073.93 | 1,404.60 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 96,554 | 11,254 | 96,554 | 11,254 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 176,598 | 90,972 | 176,598 | 90,972 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 95,138 | 9,512 | 95,138 | 9,512 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 96,569 | 11,278 | 96,569 | 11,278 |
| blob | stable | 100,000 | len | 1 / call | 1 | 96,577 | 11,286 | 96,577 | 11,286 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,971,164 | 3,368,341 | 39.71 | 33.68 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,862 | 105,083 | 1,491.11 | 820.96 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 97,083 | 11,697 | 97,083 | 11,697 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 184,351 | 98,591 | 2,880.48 | 1,540.48 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,860,798 | 1,775,032 | 18.61 | 17.75 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 265,139 | 179,360 | 2,071.40 | 1,401.25 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 97,545 | 12,245 | 97,545 | 12,245 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 96,502 | 11,211 | 96,502 | 11,211 |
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
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 96,138 | 10,912 | 96,138 | 10,912 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 176,784 | 91,070 | 176,784 | 91,070 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 260,044 | 174,465 | 8,126.38 | 5,452.03 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 179,772 | 94,162 | 179,772 | 94,162 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 247,504 | 161,925 | 7,734.50 | 5,060.16 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,933,399 | 8,847,546 | 2,181.01 | 2,160.05 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 179,388 | 93,778 | 179,388 | 93,778 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 251,049 | 165,096 | 7,845.28 | 5,159.25 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 469,609 | 383,656 | 14,675.28 | 11,989.25 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 96,186 | 10,960 | 96,186 | 10,960 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,010 | 254,923 | 341,010 | 254,923 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,179 | 93,081 | 179,179 | 93,081 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,009 | 254,911 | 341,009 | 254,911 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 96,253 | 11,027 | 96,253 | 11,027 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 96,133 | 10,907 | 96,133 | 10,907 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 407,381 | 319,782 | 407,381 | 319,782 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 792,130 | 706,063 | 7,921.30 | 7,060.63 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 407,478 | 319,879 | 407,478 | 319,879 |
| bloom-filter | stable | 10,000 | capacity | 1 / calls | 1 | 96,258 | 11,032 | 96,258 | 11,032 |
| bloom-filter | stable | 10,000 | clear | 1 / calls | 1 | 176,784 | 91,070 | 176,784 | 91,070 |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 259,780 | 174,315 | 8,118.12 | 5,447.34 |
| bloom-filter | stable | 10,000 | contains_hit_single | 1 / queries | 1 | 179,772 | 94,162 | 179,772 | 94,162 |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 247,366 | 161,901 | 7,730.19 | 5,059.41 |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,936,939 | 8,851,086 | 2,181.87 | 2,160.91 |
| bloom-filter | stable | 10,000 | contains_miss_single | 1 / absent queries | 1 | 179,325 | 93,715 | 179,325 | 93,715 |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 251,100 | 165,116 | 7,846.88 | 5,159.88 |
| bloom-filter | stable | 10,000 | extend_new32 | 32 / insertions | 1 | 469,660 | 383,676 | 14,676.88 | 11,989.88 |
| bloom-filter | stable | 10,000 | info | 1 / calls | 1 | 96,186 | 10,960 | 96,186 | 10,960 |
| bloom-filter | stable | 10,000 | insert_after_clear | 1 / insertions | 1 | 340,790 | 254,808 | 340,790 | 254,808 |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 179,179 | 93,081 | 179,179 | 93,081 |
| bloom-filter | stable | 10,000 | insert_new_single | 1 / insertions | 1 | 341,009 | 254,911 | 341,009 | 254,911 |
| bloom-filter | stable | 10,000 | is_empty_cleared | 1 / calls | 1 | 96,015 | 10,894 | 96,015 | 10,894 |
| bloom-filter | stable | 10,000 | is_empty_populated | 1 / calls | 1 | 96,253 | 11,027 | 96,253 | 11,027 |
| bloom-filter | stable | 10,000 | new_empty | 1 / calls | 1 | 407,385 | 319,786 | 407,385 | 319,786 |
| bloom-filter | stable | 10,000 | populate | 10,000 / insertion | 20 | 48,880,101 | 47,158,344 | 4,888.01 | 4,715.83 |
| bloom-filter | stable | 10,000 | with_config | 1 / calls | 1 | 407,482 | 319,883 | 407,482 | 319,883 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 96,258 | 11,032 | 96,258 | 11,032 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 176,784 | 91,070 | 176,784 | 91,070 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 426,980 | 341,515 | 13,343.12 | 10,672.34 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 179,997 | 94,387 | 179,997 | 94,387 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 494,251 | 408,786 | 15,445.34 | 12,774.56 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,108,811 | 10,022,958 | 2,467.97 | 2,447.01 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,550 | 93,940 | 179,550 | 93,940 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 418,236 | 332,252 | 13,069.88 | 10,382.88 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,796 | 870,812 | 29,899.88 | 27,212.88 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 96,186 | 10,960 | 96,186 | 10,960 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,013 | 335,031 | 421,013 | 335,031 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,402 | 93,304 | 179,402 | 93,304 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,232 | 335,134 | 421,232 | 335,134 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 96,015 | 10,894 | 96,015 | 10,894 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 96,253 | 11,027 | 96,253 | 11,027 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 407,385 | 319,786 | 407,385 | 319,786 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 603,558,349 | 586,684,426 | 6,035.58 | 5,866.84 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 407,482 | 319,883 | 407,482 | 319,883 |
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
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,129 | 259,992 | 3,461.29 | 2,599.92 |
| cell | stable | 100 | get | 100 / byte | 1 | 181,470 | 95,874 | 1,814.70 | 958.74 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,162 | 262,317 | 348,162 | 262,317 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 364,498 | 278,371 | 364,498 | 278,371 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,110 | 260,983 | 347,110 | 260,983 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 344,411 | 258,637 | 344,411 | 258,637 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 359,130 | 273,003 | 359,130 | 273,003 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,385 | 255,271 | 341,385 | 255,271 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,236 | 256,112 | 342,236 | 256,112 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 656,728 | 570,577 | 65.67 | 57.06 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 380,419 | 294,809 | 38.04 | 29.48 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 533,134 | 447,289 | 533,134 | 447,289 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 815,414 | 729,158 | 815,414 | 729,158 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 814,490 | 728,234 | 814,490 | 728,234 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 342,111 | 256,337 | 342,111 | 256,337 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 531,700 | 445,412 | 531,700 | 445,412 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 530,776 | 444,488 | 530,776 | 444,488 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 356,508 | 270,220 | 356,508 | 270,220 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,829,228 | 2,743,077 | 28.29 | 27.43 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 1,940,419 | 1,854,809 | 19.40 | 18.55 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,372 | 1,294,527 | 1,380,372 | 1,294,527 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 2,965,414 | 2,879,158 | 2,965,414 | 2,879,158 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 2,964,490 | 2,878,234 | 2,964,490 | 2,878,234 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,111 | 416,337 | 502,111 | 416,337 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,281,700 | 1,195,412 | 1,281,700 | 1,195,412 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,280,776 | 1,194,488 | 1,280,776 | 1,194,488 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 971,508 | 885,220 | 971,508 | 885,220 |
| deque | retained | 100 | back | 1 / entry | 1 | 96,451 | 11,561 | 96,451 | 11,561 |
| deque | retained | 100 | front | 1 / entry | 1 | 96,425 | 11,535 | 96,425 | 11,535 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,636 | 85,746 | 5,332.38 | 2,679.56 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 97,071 | 12,181 | 97,071 | 12,181 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 95,360 | 10,470 | 95,360 | 10,470 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 95,026 | 10,136 | 95,026 | 10,136 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 123,066 | 38,176 | 2,413.06 | 748.55 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 147,995 | 63,105 | 1,479.95 | 631.05 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,059 | 38,169 | 2,412.92 | 748.41 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 147,988 | 63,098 | 1,479.88 | 630.98 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,088 | 38,198 | 2,413.49 | 748.98 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,017 | 63,127 | 1,480.17 | 631.27 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 95,984 | 11,094 | 95,984 | 11,094 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,644 | 27,754 | 3,520.12 | 867.31 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 146,360 | 61,470 | 1,463.60 | 614.70 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,137 | 27,247 | 3,504.28 | 851.47 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,116 | 17,226 | 3,191.12 | 538.31 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 96,877 | 11,987 | 96,877 | 11,987 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 96,592 | 11,702 | 96,592 | 11,702 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 145,982 | 61,092 | 1,459.82 | 610.92 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,045 | 27,155 | 3,501.41 | 848.59 |
| deque | retained | 100 | len | 1 / call | 1 | 95,033 | 10,143 | 95,033 | 10,143 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,097 | 228,638 | 9,815.53 | 7,144.94 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,286 | 92,827 | 178,286 | 92,827 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,191 | 237,732 | 10,099.72 | 7,429.12 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 178,707 | 93,248 | 178,707 | 93,248 |
| deque | retained | 100 | populate | 100 / entry | 1 | 639,757 | 554,553 | 6,397.57 | 5,545.53 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,065 | 231,606 | 9,908.28 | 7,237.69 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 177,967 | 92,508 | 177,967 | 92,508 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,451 | 245,992 | 10,357.84 | 7,687.25 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,428 | 92,969 | 178,428 | 92,969 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 96,364 | 11,474 | 96,364 | 11,474 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,309 | 17,419 | 3,197.16 | 544.34 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,873 | 13,983 | 12,359.12 | 1,747.88 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 216,291 | 130,832 | 2,162.91 | 1,308.32 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,238 | 102,779 | 5,882.44 | 3,211.84 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,264 | 92,805 | 178,264 | 92,805 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 176,571 | 91,681 | 176,571 | 91,681 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 96,545 | 11,655 | 96,545 | 11,655 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 346,752 | 261,862 | 10,836 | 8,183.19 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,433 | 92,543 | 177,433 | 92,543 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,360 | 10,470 | 95,360 | 10,470 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,742,438 | 2,657,548 | 548.38 | 531.40 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,387,157 | 5,302,267 | 538.72 | 530.23 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,742,431 | 2,657,541 | 548.38 | 531.40 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,387,150 | 5,302,260 | 538.72 | 530.23 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,742,460 | 2,657,570 | 548.38 | 531.41 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,387,179 | 5,302,289 | 538.72 | 530.23 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 95,984 | 11,094 | 95,984 | 11,094 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,006 | 108,116 | 6,031.44 | 3,378.62 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,296,422 | 5,211,532 | 529.64 | 521.15 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,137 | 27,247 | 3,504.28 | 851.47 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,391 | 97,501 | 5,699.72 | 3,046.91 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,239 | 92,349 | 177,239 | 92,349 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 176,954 | 92,064 | 176,954 | 92,064 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,187,144 | 5,102,254 | 518.71 | 510.23 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,407 | 107,517 | 6,012.72 | 3,359.91 |
| deque | retained | 10,000 | len | 1 / call | 1 | 95,153 | 10,263 | 95,153 | 10,263 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 475,940 | 390,481 | 14,873.12 | 12,202.53 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,406 | 172,947 | 258,406 | 172,947 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 326,383 | 240,924 | 10,199.47 | 7,528.88 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 178,707 | 93,248 | 178,707 | 93,248 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,167,901 | 49,461,491 | 5,116.79 | 4,946.15 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 477,471 | 392,012 | 14,920.97 | 12,250.38 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 347,829 | 262,370 | 347,829 | 262,370 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 491,857 | 406,398 | 15,370.53 | 12,699.94 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,428 | 92,969 | 178,428 | 92,969 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 96,364 | 11,474 | 96,364 | 11,474 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,584 | 97,694 | 5,705.75 | 3,052.94 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,873 | 93,983 | 22,359.12 | 11,747.88 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 271,222 | 185,763 | 1,059.46 | 725.64 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,219 | 105,760 | 5,975.59 | 3,305 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,264 | 92,805 | 178,264 | 92,805 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 176,571 | 91,681 | 176,571 | 91,681 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 96,545 | 11,655 | 96,545 | 11,655 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,612 | 1,312,722 | 43,675.38 | 41,022.56 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,795 | 172,905 | 257,795 | 172,905 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,360 | 10,470 | 95,360 | 10,470 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,310,564 | 26,225,674 | 526.20 | 524.50 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,602,991 | 52,518,101 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,310,557 | 26,225,667 | 526.20 | 524.50 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,602,984 | 52,518,094 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,310,586 | 26,225,696 | 526.20 | 524.50 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,603,013 | 52,518,123 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 95,984 | 11,094 | 95,984 | 11,094 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,368 | 188,478 | 8,542.75 | 5,889.94 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,702,256 | 51,617,366 | 517.02 | 516.17 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,137 | 27,247 | 3,504.28 | 851.47 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,313 | 177,423 | 8,197.28 | 5,544.47 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,601 | 172,711 | 257,601 | 172,711 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,316 | 172,426 | 257,316 | 172,426 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,602,978 | 50,518,088 | 506.03 | 505.18 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,769 | 187,879 | 8,524.03 | 5,871.22 |
| deque | retained | 100,000 | len | 1 / call | 1 | 95,153 | 10,263 | 95,153 | 10,263 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,362 | 550,903 | 19,886.31 | 17,215.72 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,406 | 172,947 | 258,406 | 172,947 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,805 | 321,346 | 12,712.66 | 10,042.06 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 178,707 | 93,248 | 178,707 | 93,248 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,853,468 | 525,129,682 | 5,418.53 | 5,251.30 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 637,871 | 552,412 | 19,933.47 | 17,262.88 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 337,967 | 252,508 | 337,967 | 252,508 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,257 | 486,798 | 17,883.03 | 15,212.44 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,428 | 92,969 | 178,428 | 92,969 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 96,364 | 11,474 | 96,364 | 11,474 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,506 | 177,616 | 8,203.31 | 5,550.50 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,873 | 93,983 | 22,359.12 | 11,747.88 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 354,598 | 269,139 | 1,385.15 | 1,051.32 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,641 | 186,182 | 8,488.78 | 5,818.19 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,264 | 92,805 | 178,264 | 92,805 |
| deque | stable | 100 | back | 1 / entry | 1 | 177,333 | 92,221 | 177,333 | 92,221 |
| deque | stable | 100 | front | 1 / entry | 1 | 177,307 | 92,195 | 177,307 | 92,195 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,229 | 166,003 | 7,850.91 | 5,187.59 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 177,754 | 92,642 | 177,754 | 92,642 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 96,115 | 11,003 | 96,115 | 11,003 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 95,892 | 10,780 | 95,892 | 10,780 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 208,861 | 123,749 | 4,095.31 | 2,426.45 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 238,798 | 153,686 | 2,387.98 | 1,536.86 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,854 | 123,742 | 4,095.18 | 2,426.31 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,791 | 153,679 | 2,387.91 | 1,536.79 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,879 | 123,758 | 4,095.67 | 2,426.63 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,816 | 153,695 | 2,388.16 | 1,536.95 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 176,876 | 91,650 | 176,876 | 91,650 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,688 | 111,462 | 6,146.50 | 3,483.19 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 237,388 | 152,162 | 2,373.88 | 1,521.62 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,269 | 111,043 | 6,133.41 | 3,470.09 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,664 | 99,444 | 5,770.75 | 3,107.62 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 177,456 | 92,344 | 177,456 | 92,344 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 177,396 | 92,170 | 177,396 | 92,170 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,785 | 151,673 | 2,367.85 | 1,516.73 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,089 | 110,863 | 6,127.78 | 3,464.47 |
| deque | stable | 100 | len | 1 / call | 1 | 95,899 | 10,787 | 95,899 | 10,787 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,747 | 388,952 | 14,835.84 | 12,154.75 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,355 | 173,674 | 259,355 | 173,674 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,705 | 394,910 | 15,022.03 | 12,340.94 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 339,572 | 253,891 | 339,572 | 253,891 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,013 | 689,473 | 7,750.13 | 6,894.73 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,358 | 385,563 | 14,729.94 | 12,048.84 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 338,728 | 253,047 | 338,728 | 253,047 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 482,861 | 397,066 | 15,089.41 | 12,408.31 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,096 | 253,415 | 339,096 | 253,415 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 177,256 | 92,030 | 177,256 | 92,030 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,857 | 99,637 | 5,776.78 | 3,113.66 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,696 | 94,483 | 22,462 | 11,810.38 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,581 | 287,900 | 3,735.81 | 2,879 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,063 | 262,382 | 10,876.97 | 8,199.44 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,025 | 253,344 | 339,025 | 253,344 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 177,567 | 92,341 | 177,567 | 92,341 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 177,541 | 92,315 | 177,541 | 92,315 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 343,686 | 258,460 | 10,740.19 | 8,076.88 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,253 | 93,027 | 178,253 | 93,027 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,340 | 11,114 | 96,340 | 11,114 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 96,126 | 10,900 | 96,126 | 10,900 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,329,706 | 3,244,480 | 665.81 | 648.77 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,400,593 | 6,315,367 | 640.06 | 631.54 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,329,699 | 3,244,473 | 665.81 | 648.76 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,400,586 | 6,315,360 | 640.06 | 631.54 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,329,503 | 3,244,391 | 665.77 | 648.75 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,400,390 | 6,315,278 | 640.04 | 631.53 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,876 | 91,650 | 176,876 | 91,650 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 276,962 | 191,736 | 8,655.06 | 5,991.75 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,309,858 | 6,224,632 | 630.99 | 622.46 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,269 | 111,043 | 6,133.41 | 3,470.09 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,376 | 179,150 | 8,261.75 | 5,598.44 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 177,955 | 92,729 | 177,955 | 92,729 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,670 | 92,444 | 177,670 | 92,444 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,200,580 | 6,115,354 | 620.06 | 611.54 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,363 | 191,137 | 8,636.34 | 5,973.03 |
| deque | stable | 10,000 | len | 1 / call | 1 | 96,133 | 10,907 | 96,133 | 10,907 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 637,140 | 551,345 | 19,910.62 | 17,229.53 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,589 | 173,794 | 259,589 | 173,794 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 484,372 | 398,577 | 15,136.62 | 12,455.53 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 339,797 | 254,002 | 339,797 | 254,002 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,275,503 | 49,562,033 | 5,127.55 | 4,956.20 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 631,648 | 545,853 | 19,739 | 17,057.91 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 507,392 | 421,711 | 507,392 | 421,711 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 643,151 | 557,356 | 20,098.47 | 17,417.38 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,096 | 253,415 | 339,096 | 253,415 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 177,256 | 92,030 | 177,256 | 92,030 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,569 | 179,343 | 8,267.78 | 5,604.47 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,811 | 94,699 | 22,476.38 | 11,837.38 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 424,122 | 338,327 | 1,656.73 | 1,321.59 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 350,769 | 264,974 | 10,961.53 | 8,280.44 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,250 | 253,455 | 339,250 | 253,455 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 177,567 | 92,341 | 177,567 | 92,341 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 177,541 | 92,315 | 177,541 | 92,315 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 911,906 | 826,680 | 28,497.06 | 25,833.75 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,527 | 173,301 | 258,527 | 173,301 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,340 | 11,114 | 96,340 | 11,114 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 96,126 | 10,900 | 96,126 | 10,900 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,454,016 | 31,368,790 | 629.07 | 627.36 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,728,883 | 62,643,657 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,454,009 | 31,368,783 | 629.07 | 627.36 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,728,876 | 62,643,650 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,453,813 | 31,368,701 | 629.06 | 627.36 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,728,680 | 62,643,568 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,876 | 91,650 | 176,876 | 91,650 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,236 | 192,010 | 8,663.62 | 6,000.31 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,828,148 | 61,742,922 | 618.28 | 617.43 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,269 | 111,043 | 6,133.41 | 3,470.09 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,146 | 178,920 | 8,254.56 | 5,591.25 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,229 | 173,003 | 258,229 | 173,003 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 257,944 | 172,718 | 257,944 | 172,718 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,728,870 | 60,643,644 | 607.29 | 606.44 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,637 | 191,411 | 8,644.91 | 5,981.59 |
| deque | stable | 100,000 | len | 1 / call | 1 | 96,133 | 10,907 | 96,133 | 10,907 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 717,474 | 631,679 | 22,421.06 | 19,739.97 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,589 | 173,794 | 259,589 | 173,794 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,706 | 478,911 | 17,647.06 | 14,965.97 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 339,797 | 254,002 | 339,797 | 254,002 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 550,966,472 | 534,172,970 | 5,509.66 | 5,341.73 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 631,960 | 546,165 | 19,748.75 | 17,067.66 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 418,728 | 333,047 | 418,728 | 333,047 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,463 | 557,668 | 20,108.22 | 17,427.12 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,096 | 253,415 | 339,096 | 253,415 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 177,256 | 92,030 | 177,256 | 92,030 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,339 | 179,113 | 8,260.59 | 5,597.28 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,811 | 94,699 | 22,476.38 | 11,837.38 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 506,794 | 420,999 | 1,979.66 | 1,644.53 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,103 | 345,308 | 13,471.97 | 10,790.88 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,250 | 253,455 | 339,250 | 253,455 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 109,992 | 24,718 | 109,992 | 24,718 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 382,659 | 297,385 | 382,659 | 297,385 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 382,711 | 297,437 | 382,711 | 297,437 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 122,000 | 36,726 | 122,000 | 36,726 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 701,255 | 615,167 | 7,012.55 | 6,151.67 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 348,313 | 262,225 | 10,884.78 | 8,194.53 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,593 | 14,319 | 99,593 | 14,319 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 98,745 | 13,471 | 98,745 | 13,471 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 344,215 | 258,941 | 3,442.15 | 2,589.41 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 383,313 | 298,039 | 3,833.13 | 2,980.39 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 188,781 | 103,019 | 188,781 | 103,019 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 101,802 | 16,040 | 101,802 | 16,040 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 640,111 | 554,494 | 20,003.47 | 17,327.94 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 123,206 | 37,932 | 123,206 | 37,932 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 382,036 | 296,762 | 382,036 | 296,762 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 391,578 | 306,304 | 3,915.78 | 3,063.04 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 384,332 | 299,058 | 3,843.32 | 2,990.58 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 203,224 | 117,981 | 6,350.75 | 3,686.91 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 99,724 | 14,450 | 99,724 | 14,450 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 100,757 | 15,483 | 100,757 | 15,483 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 99,357 | 14,083 | 99,357 | 14,083 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 178,712 | 93,469 | 5,584.75 | 2,920.91 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 98,790 | 13,516 | 98,790 | 13,516 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 187,530 | 101,768 | 187,530 | 101,768 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 743,689 | 657,958 | 23,240.28 | 20,561.19 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 197,561 | 111,799 | 197,561 | 111,799 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,422 | 112,660 | 198,422 | 112,660 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,094 | 10,204 | 95,094 | 10,204 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 384,105 | 298,831 | 3,841.05 | 2,988.31 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 219,093 | 133,720 | 6,846.66 | 4,178.75 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 344,925 | 259,651 | 3,449.25 | 2,596.51 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 344,037 | 258,763 | 3,440.37 | 2,587.63 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,101 | 10,211 | 95,101 | 10,211 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 246,531 | 159,268 | 246,531 | 159,268 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,086,187 | 2,000,008 | 20,861.87 | 20,000.08 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 186,816 | 101,054 | 186,816 | 101,054 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 196,847 | 111,085 | 196,847 | 111,085 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,678 | 104,916 | 190,678 | 104,916 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 101,665 | 15,903 | 101,665 | 15,903 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 188,791 | 103,029 | 188,791 | 103,029 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 101,836 | 16,074 | 101,836 | 16,074 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,270 | 9,380 | 94,270 | 9,380 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 187,897 | 102,135 | 187,897 | 102,135 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 197,552 | 111,790 | 197,552 | 111,790 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,015 | 105,253 | 191,015 | 105,253 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 101,621 | 15,859 | 101,621 | 15,859 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 639,887 | 554,270 | 19,996.47 | 17,320.94 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 383,908 | 298,634 | 3,839.08 | 2,986.34 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 343,707 | 258,433 | 3,437.07 | 2,584.33 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 188,417 | 102,655 | 188,417 | 102,655 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 198,057 | 112,295 | 198,057 | 112,295 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 383,723 | 298,449 | 3,837.23 | 2,984.49 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 382,698 | 297,424 | 3,826.98 | 2,974.24 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 525,056 | 439,782 | 525,056 | 439,782 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 35,868,571 | 35,783,297 | 35,868,571 | 35,783,297 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 35,878,523 | 35,793,249 | 35,878,523 | 35,793,249 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 23,327,307 | 23,242,033 | 23,327,307 | 23,242,033 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 129,441,330 | 128,580,450 | 12,944.13 | 12,858.05 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,311,346 | 3,225,258 | 103,479.56 | 100,789.31 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 340,381 | 255,107 | 340,381 | 255,107 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 259,743 | 174,469 | 259,743 | 174,469 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 32,207,228 | 32,121,954 | 3,220.72 | 3,212.20 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 36,117,226 | 36,031,952 | 3,611.72 | 3,603.20 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 511,394 | 425,632 | 511,394 | 425,632 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 265,532 | 179,770 | 265,532 | 179,770 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,194,991 | 4,108,871 | 131,093.47 | 128,402.22 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 23,322,329 | 23,237,055 | 23,322,329 | 23,237,055 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 35,867,828 | 35,782,554 | 35,867,828 | 35,782,554 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 36,827,770 | 36,742,496 | 3,682.78 | 3,674.25 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 36,097,824 | 36,012,550 | 3,609.78 | 3,601.26 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,632,545 | 2,547,416 | 82,267.03 | 79,606.75 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,512 | 255,238 | 340,512 | 255,238 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 341,447 | 256,173 | 341,447 | 256,173 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 260,368 | 175,094 | 260,368 | 175,094 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,884,325 | 1,799,196 | 58,885.16 | 56,224.88 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 259,788 | 174,514 | 259,788 | 174,514 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 510,143 | 424,381 | 510,143 | 424,381 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,616,623 | 4,530,649 | 144,269.47 | 141,582.78 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,066 | 515,304 | 601,066 | 515,304 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,353 | 515,591 | 601,353 | 515,591 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,214 | 10,324 | 95,214 | 10,324 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 36,156,997 | 36,071,723 | 3,615.70 | 3,607.17 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,683,649 | 1,598,520 | 52,614.03 | 49,953.75 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 32,207,317 | 32,122,043 | 3,220.73 | 3,212.20 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 32,157,550 | 32,072,276 | 3,215.76 | 3,207.23 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 95,221 | 10,331 | 95,221 | 10,331 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 732,033 | 644,770 | 732,033 | 644,770 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 292,775,025 | 291,050,712 | 29,277.50 | 29,105.07 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 509,429 | 423,667 | 509,429 | 423,667 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 600,352 | 514,590 | 600,352 | 514,590 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 692,263 | 606,175 | 692,263 | 606,175 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,395 | 179,633 | 265,395 | 179,633 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 511,404 | 425,642 | 511,404 | 425,642 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 265,566 | 179,804 | 265,566 | 179,804 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 94,270 | 9,380 | 94,270 | 9,380 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 510,510 | 424,748 | 510,510 | 424,748 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 601,057 | 515,295 | 601,057 | 515,295 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 692,600 | 606,512 | 692,600 | 606,512 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,351 | 179,589 | 265,351 | 179,589 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,193,521 | 4,107,433 | 131,047.53 | 128,357.28 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 36,137,000 | 36,051,726 | 3,613.70 | 3,605.17 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 32,157,220 | 32,071,946 | 3,215.72 | 3,207.19 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 511,030 | 425,268 | 511,030 | 425,268 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 601,562 | 515,800 | 601,562 | 515,800 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 36,117,015 | 36,031,741 | 3,611.70 | 3,603.17 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 36,057,211 | 35,971,937 | 3,605.72 | 3,597.19 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 440,124 | 354,850 | 440,124 | 354,850 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,523,856 | 392,438,582 | 392,523,856 | 392,438,582 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,623,808 | 392,538,534 | 392,623,808 | 392,538,534 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,157,406 | 125,072,132 | 125,157,406 | 125,072,132 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,792,823,387 | 6,784,386,763 | 67,928.23 | 67,843.87 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,404,152 | 5,318,064 | 168,879.75 | 166,189.50 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 420,880 | 335,606 | 420,880 | 335,606 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 340,158 | 254,884 | 340,158 | 254,884 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 355,922,808 | 355,837,534 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,022,806 | 394,937,532 | 3,950.23 | 3,949.38 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 593,952 | 508,190 | 593,952 | 508,190 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,197 | 261,435 | 347,197 | 261,435 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,493,930 | 8,407,810 | 265,435.31 | 262,744.06 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 125,133,457 | 125,048,183 | 125,133,457 | 125,048,183 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 392,523,113 | 392,437,839 | 392,523,113 | 392,437,839 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 402,123,055 | 402,037,781 | 4,021.23 | 4,020.38 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 394,823,109 | 394,737,835 | 3,948.23 | 3,947.38 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,648,135 | 6,563,006 | 207,754.22 | 205,093.94 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,011 | 335,737 | 421,011 | 335,737 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 421,946 | 336,672 | 421,946 | 336,672 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 340,783 | 255,509 | 340,783 | 255,509 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,137,160 | 4,052,031 | 129,286.25 | 126,625.97 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,203 | 254,929 | 340,203 | 254,929 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 592,701 | 506,939 | 592,701 | 506,939 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,559,498 | 7,473,524 | 236,234.31 | 233,547.62 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,218 | 597,456 | 683,218 | 597,456 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 832,329 | 746,109 | 832,329 | 746,109 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,214 | 10,324 | 95,214 | 10,324 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,422,282 | 395,337,008 | 3,954.22 | 3,953.37 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,731,810 | 2,646,416 | 85,369.06 | 82,700.50 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 355,922,602 | 355,837,328 | 3,559.23 | 3,558.37 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,423,130 | 355,337,856 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,221 | 10,331 | 95,221 | 10,331 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 566,396 | 479,133 | 566,396 | 479,133 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,326,829,046 | 6,309,928,679 | 63,268.29 | 63,099.29 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 591,987 | 506,225 | 591,987 | 506,225 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 682,504 | 596,742 | 682,504 | 596,742 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,514 | 590,752 | 676,514 | 590,752 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,060 | 261,298 | 347,060 | 261,298 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 593,962 | 508,200 | 593,962 | 508,200 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,231 | 261,469 | 347,231 | 261,469 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,270 | 9,380 | 94,270 | 9,380 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,068 | 507,306 | 593,068 | 507,306 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 683,209 | 597,447 | 683,209 | 597,447 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 676,851 | 591,089 | 676,851 | 591,089 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,016 | 261,254 | 347,016 | 261,254 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,496,523 | 8,410,435 | 265,516.34 | 262,826.09 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,222,285 | 395,137,011 | 3,952.22 | 3,951.37 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,422,800 | 355,337,526 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 593,588 | 507,826 | 593,588 | 507,826 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 683,716 | 597,954 | 683,716 | 597,954 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,022,300 | 394,937,026 | 3,950.22 | 3,949.37 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,422,791 | 394,337,517 | 3,944.23 | 3,943.38 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 194,137 | 108,527 | 194,137 | 108,527 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 529,557 | 443,947 | 529,557 | 443,947 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 529,609 | 443,999 | 529,609 | 443,999 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 208,995 | 123,385 | 208,995 | 123,385 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 852,728 | 766,304 | 8,527.28 | 7,663.04 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 507,935 | 421,511 | 15,872.97 | 13,172.22 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 183,283 | 97,787 | 183,283 | 97,787 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 182,299 | 96,803 | 182,299 | 96,803 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 480,684 | 395,074 | 4,806.84 | 3,950.74 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 530,182 | 444,572 | 5,301.82 | 4,445.72 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 352,864 | 266,766 | 352,864 | 266,766 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,738 | 99,640 | 185,738 | 99,640 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 833,032 | 747,079 | 26,032.25 | 23,346.22 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 210,201 | 124,591 | 210,201 | 124,591 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 528,934 | 443,324 | 528,934 | 443,324 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 538,476 | 452,866 | 5,384.76 | 4,528.66 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 531,230 | 445,620 | 5,312.30 | 4,456.20 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 335,111 | 249,532 | 10,472.22 | 7,797.88 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 183,651 | 98,041 | 183,651 | 98,041 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 184,468 | 98,972 | 184,468 | 98,972 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 182,924 | 97,428 | 182,924 | 97,428 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 290,925 | 205,346 | 9,091.41 | 6,417.06 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 182,573 | 96,963 | 182,573 | 96,963 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,509 | 265,411 | 351,509 | 265,411 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 909,926 | 823,859 | 28,435.19 | 25,745.59 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 360,416 | 274,318 | 360,416 | 274,318 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,328 | 275,230 | 361,328 | 275,230 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,113 | 10,887 | 96,113 | 10,887 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 531,003 | 445,393 | 5,310.03 | 4,453.93 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 322,538 | 236,819 | 10,079.31 | 7,400.59 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 481,423 | 395,813 | 4,814.23 | 3,958.13 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 480,506 | 394,896 | 4,805.06 | 3,948.96 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,120 | 10,894 | 96,120 | 10,894 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 398,973 | 311,374 | 398,973 | 311,374 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,110,046 | 2,023,537 | 21,100.46 | 20,235.37 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 350,795 | 264,697 | 350,795 | 264,697 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 359,702 | 273,604 | 359,702 | 273,604 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,171 | 268,073 | 354,171 | 268,073 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,601 | 99,503 | 185,601 | 99,503 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 352,874 | 266,776 | 352,874 | 266,776 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,772 | 99,674 | 185,772 | 99,674 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,289 | 10,063 | 95,289 | 10,063 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 351,980 | 265,882 | 351,980 | 265,882 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 360,407 | 274,309 | 360,407 | 274,309 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,612 | 268,514 | 354,612 | 268,514 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,557 | 99,459 | 185,557 | 99,459 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 832,757 | 746,804 | 26,023.66 | 23,337.62 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 530,806 | 445,196 | 5,308.06 | 4,451.96 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 480,176 | 394,566 | 4,801.76 | 3,945.66 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,500 | 266,402 | 352,500 | 266,402 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 360,912 | 274,814 | 360,912 | 274,814 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 530,621 | 445,011 | 5,306.21 | 4,450.11 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 529,567 | 443,957 | 5,295.67 | 4,439.57 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 450,786 | 365,290 | 450,786 | 365,290 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 44,211,060 | 44,125,564 | 44,211,060 | 44,125,564 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 44,221,012 | 44,135,516 | 44,221,012 | 44,135,516 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 28,517,492 | 28,431,996 | 28,517,492 | 28,431,996 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 130,186,897 | 129,323,692 | 13,018.69 | 12,932.37 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 3,782,930 | 3,696,609 | 118,216.56 | 115,519.03 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 185,327 | 99,686 | 185,327 | 99,686 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 184,553 | 98,912 | 184,553 | 98,912 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 39,512,323 | 39,426,713 | 3,951.23 | 3,942.67 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 44,462,321 | 44,376,711 | 4,446.23 | 4,437.67 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 436,003 | 350,019 | 436,003 | 350,019 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 190,219 | 104,235 | 190,219 | 104,235 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,495,835 | 4,409,369 | 140,494.84 | 137,792.78 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 28,512,523 | 28,427,027 | 28,512,523 | 28,427,027 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 44,210,551 | 44,124,941 | 44,210,551 | 44,124,941 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 45,170,493 | 45,084,883 | 4,517.05 | 4,508.49 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 44,440,547 | 44,354,937 | 4,444.05 | 4,435.49 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 796,342 | 710,867 | 24,885.69 | 22,214.59 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,190 | 99,694 | 185,190 | 99,694 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 186,401 | 100,760 | 186,401 | 100,760 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 185,178 | 99,537 | 185,178 | 99,537 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 666,984 | 581,509 | 20,843.25 | 18,172.16 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,322 | 98,826 | 184,322 | 98,826 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 434,648 | 348,664 | 434,648 | 348,664 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,333,925 | 4,247,573 | 135,435.16 | 132,736.66 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,447 | 518,463 | 604,447 | 518,463 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 604,959 | 518,975 | 604,959 | 518,975 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,233 | 11,007 | 96,233 | 11,007 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 44,499,720 | 44,414,110 | 4,449.97 | 4,441.41 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,876,031 | 1,790,280 | 58,625.97 | 55,946.25 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 39,510,040 | 39,424,430 | 3,951.00 | 3,942.44 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 39,462,645 | 39,377,035 | 3,946.26 | 3,937.70 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 96,240 | 11,014 | 96,240 | 11,014 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 398,977 | 311,378 | 398,977 | 311,378 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 303,512,152 | 301,780,539 | 30,351.22 | 30,178.05 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 434,159 | 348,061 | 434,159 | 348,061 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 603,958 | 517,860 | 603,958 | 517,860 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 697,672 | 611,351 | 697,672 | 611,351 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,082 | 104,098 | 190,082 | 104,098 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 436,013 | 350,029 | 436,013 | 350,029 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 190,253 | 104,269 | 190,253 | 104,269 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 95,289 | 10,063 | 95,289 | 10,063 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 435,119 | 349,135 | 435,119 | 349,135 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 604,438 | 518,454 | 604,438 | 518,454 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 698,145 | 611,824 | 698,145 | 611,824 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 190,038 | 104,054 | 190,038 | 104,054 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,484,451 | 4,398,130 | 140,139.09 | 137,441.56 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 44,479,723 | 44,394,113 | 4,447.97 | 4,439.41 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 39,462,315 | 39,376,705 | 3,946.23 | 3,937.67 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 435,639 | 349,655 | 435,639 | 349,655 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 604,943 | 518,959 | 604,943 | 518,959 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 44,459,738 | 44,374,128 | 4,445.97 | 4,437.41 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 44,402,306 | 44,316,696 | 4,440.23 | 4,431.67 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 284,494 | 198,998 | 284,494 | 198,998 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 486,317,696 | 486,232,200 | 486,317,696 | 486,232,200 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 486,417,648 | 486,332,152 | 486,417,648 | 486,332,152 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 148,743,410 | 148,657,914 | 148,743,410 | 148,657,914 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,795,902,509 | 6,787,443,056 | 67,959.03 | 67,874.43 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,717,098 | 5,630,777 | 178,659.31 | 175,961.78 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 186,314 | 100,673 | 186,314 | 100,673 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,456 | 99,815 | 185,456 | 99,815 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 439,349,513 | 439,263,903 | 4,393.50 | 4,392.64 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 488,849,511 | 488,763,901 | 4,888.50 | 4,887.64 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,270 | 353,286 | 439,270 | 353,286 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,372 | 106,388 | 192,372 | 106,388 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,087,836 | 6,001,370 | 190,244.88 | 187,542.81 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 148,719,470 | 148,633,974 | 148,719,470 | 148,633,974 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 486,317,187 | 486,231,577 | 486,317,187 | 486,231,577 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 495,917,129 | 495,831,519 | 4,959.17 | 4,958.32 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 488,617,183 | 488,531,573 | 4,886.17 | 4,885.32 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 907,548 | 822,073 | 28,360.88 | 25,689.78 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,177 | 100,681 | 186,177 | 100,681 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 187,388 | 101,747 | 187,388 | 101,747 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 186,081 | 100,440 | 186,081 | 100,440 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 692,995 | 607,520 | 21,656.09 | 18,985 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,225 | 99,729 | 185,225 | 99,729 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 437,915 | 351,931 | 437,915 | 351,931 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,732,047 | 6,645,695 | 210,376.47 | 207,677.97 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,312 | 681,328 | 767,312 | 681,328 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,125 | 982,672 | 1,069,125 | 982,672 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,233 | 11,007 | 96,233 | 11,007 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 489,216,356 | 489,130,746 | 4,892.16 | 4,891.31 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,684,679 | 2,599,063 | 83,896.22 | 81,220.72 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 439,316,676 | 439,231,066 | 4,393.17 | 4,392.31 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 438,849,835 | 438,764,225 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,240 | 11,014 | 96,240 | 11,014 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 398,977 | 311,378 | 398,977 | 311,378 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,466,418,137 | 6,449,447,176 | 64,664.18 | 64,494.47 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,426 | 351,328 | 437,426 | 351,328 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 766,823 | 680,725 | 766,823 | 680,725 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,922 | 594,938 | 680,922 | 594,938 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,235 | 106,251 | 192,235 | 106,251 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,280 | 353,296 | 439,280 | 353,296 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,406 | 106,422 | 192,406 | 106,422 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,289 | 10,063 | 95,289 | 10,063 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,386 | 352,402 | 438,386 | 352,402 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 767,303 | 681,319 | 767,303 | 681,319 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,363 | 595,379 | 681,363 | 595,379 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,191 | 106,207 | 192,191 | 106,207 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,082,087 | 5,995,766 | 190,065.22 | 187,367.69 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 489,016,359 | 488,930,749 | 4,890.16 | 4,889.31 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 438,849,505 | 438,763,895 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 438,906 | 352,922 | 438,906 | 352,922 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 767,810 | 681,826 | 767,810 | 681,826 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 488,816,374 | 488,730,764 | 4,888.16 | 4,887.31 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 488,249,496 | 488,163,886 | 4,882.49 | 4,881.64 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 109,406 | 24,132 | 109,406 | 24,132 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 321,319 | 236,045 | 321,319 | 236,045 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 321,361 | 236,087 | 321,361 | 236,087 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 118,951 | 33,677 | 118,951 | 33,677 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 688,905 | 602,817 | 6,889.05 | 6,028.17 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 344,395 | 258,307 | 10,762.34 | 8,072.09 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 195,412 | 110,169 | 6,106.62 | 3,442.78 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,495 | 14,221 | 99,495 | 14,221 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 177,428 | 92,185 | 5,544.62 | 2,880.78 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 98,765 | 13,491 | 98,765 | 13,491 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 551,354 | 465,737 | 17,229.81 | 14,554.28 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 118,956 | 33,682 | 118,956 | 33,682 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 321,369 | 236,095 | 321,369 | 236,095 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 320,630 | 235,356 | 3,206.30 | 2,353.56 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 321,513 | 236,239 | 3,215.13 | 2,362.39 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,575 | 14,301 | 99,575 | 14,301 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 98,774 | 13,500 | 98,774 | 13,500 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,607 | 16,845 | 102,607 | 16,845 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 724,439 | 638,708 | 22,638.72 | 19,959.62 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 196,978 | 111,216 | 196,978 | 111,216 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 197,837 | 112,075 | 197,837 | 112,075 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,096 | 10,206 | 95,096 | 10,206 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 321,438 | 236,164 | 3,214.38 | 2,361.64 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 181,644 | 96,391 | 5,676.38 | 3,012.22 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,105 | 10,215 | 95,105 | 10,215 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 246,555 | 159,292 | 246,555 | 159,292 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,030,915 | 1,944,713 | 20,309.15 | 19,447.13 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,576 | 104,814 | 190,576 | 104,814 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 101,682 | 15,920 | 101,682 | 15,920 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,290 | 9,400 | 94,290 | 9,400 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 193,597 | 107,835 | 193,597 | 107,835 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,048 | 12,286 | 98,048 | 12,286 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 551,284 | 465,667 | 17,227.62 | 14,552.09 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 320,448 | 235,174 | 3,204.48 | 2,351.74 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 523,298 | 438,024 | 523,298 | 438,024 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 29,738,569 | 29,653,295 | 29,738,569 | 29,653,295 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 29,748,511 | 29,663,237 | 29,748,511 | 29,663,237 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 19,539,027 | 19,453,753 | 19,539,027 | 19,453,753 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 128,201,830 | 127,340,950 | 12,820.18 | 12,734.09 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,307,428 | 3,221,340 | 103,357.12 | 100,666.88 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,624,733 | 2,539,604 | 82,022.91 | 79,362.62 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 340,283 | 255,009 | 340,283 | 255,009 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,883,041 | 1,797,912 | 58,845.03 | 56,184.75 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 259,763 | 174,489 | 259,763 | 174,489 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,706,395 | 3,620,275 | 115,824.84 | 113,133.59 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 19,539,032 | 19,453,758 | 19,539,032 | 19,453,758 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 29,748,519 | 29,663,245 | 29,748,519 | 29,663,245 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 29,737,760 | 29,652,486 | 2,973.78 | 2,965.25 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 29,817,843 | 29,732,569 | 2,981.78 | 2,973.26 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,363 | 255,089 | 340,363 | 255,089 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 259,772 | 174,498 | 259,772 | 174,498 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 345,612 | 259,850 | 345,612 | 259,850 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,597,054 | 4,511,080 | 143,657.94 | 140,971.25 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 600,483 | 514,721 | 600,483 | 514,721 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 600,772 | 515,010 | 600,772 | 515,010 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 95,216 | 10,326 | 95,216 | 10,326 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 29,887,068 | 29,801,794 | 2,988.71 | 2,980.18 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,644,567 | 1,559,293 | 51,392.72 | 48,727.91 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 95,225 | 10,335 | 95,225 | 10,335 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 732,057 | 644,794 | 732,057 | 644,794 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 287,244,998 | 285,522,322 | 28,724.50 | 28,552.23 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 692,187 | 606,099 | 692,187 | 606,099 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,412 | 179,650 | 265,412 | 179,650 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 94,290 | 9,400 | 94,290 | 9,400 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 696,002 | 609,914 | 696,002 | 609,914 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,052 | 173,290 | 259,052 | 173,290 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,705,015 | 3,618,927 | 115,781.72 | 113,091.47 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 29,787,078 | 29,701,804 | 2,978.71 | 2,970.18 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 439,616 | 354,342 | 439,616 | 354,342 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 331,225,410 | 331,140,136 | 331,225,410 | 331,140,136 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 331,325,352 | 331,240,078 | 331,325,352 | 331,240,078 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 109,740,305 | 109,655,031 | 109,740,305 | 109,655,031 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,780,428,287 | 6,771,991,663 | 67,804.28 | 67,719.92 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,400,234 | 5,314,146 | 168,757.31 | 166,067.06 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,640,323 | 6,555,194 | 207,510.09 | 204,849.81 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 420,782 | 335,508 | 420,782 | 335,508 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,135,876 | 4,050,747 | 129,246.12 | 126,585.84 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 340,178 | 254,904 | 340,178 | 254,904 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,286,520 | 7,200,400 | 227,703.75 | 225,012.50 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 109,740,310 | 109,655,036 | 109,740,310 | 109,655,036 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 331,325,360 | 331,240,086 | 331,325,360 | 331,240,086 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 331,224,601 | 331,139,327 | 3,312.25 | 3,311.39 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 332,024,684 | 331,939,410 | 3,320.25 | 3,319.39 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 420,862 | 335,588 | 420,862 | 335,588 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,187 | 254,913 | 340,187 | 254,913 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 427,778 | 342,016 | 427,778 | 342,016 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,539,318 | 7,453,344 | 235,603.69 | 232,917 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 682,637 | 596,875 | 682,637 | 596,875 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 831,739 | 745,519 | 831,739 | 745,519 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,216 | 10,326 | 95,216 | 10,326 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 332,723,909 | 332,638,635 | 3,327.24 | 3,326.39 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,692,936 | 2,607,662 | 84,154.25 | 81,489.44 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,225 | 10,335 | 95,225 | 10,335 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 566,420 | 479,157 | 566,420 | 479,157 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,272,008,043 | 6,255,125,808 | 62,720.08 | 62,551.26 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,412 | 590,650 | 676,412 | 590,650 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,077 | 261,315 | 347,077 | 261,315 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,290 | 9,400 | 94,290 | 9,400 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 680,729 | 594,967 | 680,729 | 594,967 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 339,470 | 253,708 | 339,470 | 253,708 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,287,635 | 7,201,547 | 227,738.59 | 225,048.34 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 331,723,919 | 331,638,645 | 3,317.24 | 3,316.39 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 193,447 | 107,837 | 193,447 | 107,837 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 457,817 | 372,207 | 457,817 | 372,207 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 457,859 | 372,249 | 457,859 | 372,249 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 205,426 | 119,816 | 205,426 | 119,816 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 840,389 | 753,965 | 8,403.89 | 7,539.65 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 504,028 | 417,604 | 15,750.88 | 13,050.12 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 327,291 | 241,712 | 10,227.84 | 7,553.50 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 183,414 | 97,804 | 183,414 | 97,804 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 289,641 | 204,062 | 9,051.28 | 6,376.94 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 182,548 | 96,938 | 182,548 | 96,938 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 745,752 | 659,799 | 23,304.75 | 20,618.72 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 205,431 | 119,821 | 205,431 | 119,821 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 457,867 | 372,257 | 457,867 | 372,257 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 457,128 | 371,518 | 4,571.28 | 3,715.18 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 458,011 | 372,401 | 4,580.11 | 3,724.01 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 183,494 | 97,884 | 183,494 | 97,884 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 182,557 | 96,947 | 182,557 | 96,947 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,690 | 100,592 | 186,690 | 100,592 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 890,687 | 804,620 | 27,833.97 | 25,144.38 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 359,844 | 273,746 | 359,844 | 273,746 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 360,754 | 274,656 | 360,754 | 274,656 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,115 | 10,889 | 96,115 | 10,889 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 457,936 | 372,326 | 4,579.36 | 3,723.26 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,083 | 195,354 | 8,783.84 | 6,104.81 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,124 | 10,898 | 96,124 | 10,898 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 398,997 | 311,398 | 398,997 | 311,398 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,068,557 | 1,982,131 | 20,685.57 | 19,821.31 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,080 | 267,982 | 354,080 | 267,982 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,629 | 99,531 | 185,629 | 99,531 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,309 | 10,083 | 95,309 | 10,083 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 358,642 | 272,544 | 358,642 | 272,544 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 181,995 | 95,897 | 181,995 | 95,897 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 745,653 | 659,700 | 23,301.66 | 20,615.62 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 456,946 | 371,336 | 4,569.46 | 3,713.36 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 448,716 | 363,220 | 448,716 | 363,220 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 37,041,058 | 36,955,562 | 37,041,058 | 36,955,562 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 37,051,000 | 36,965,504 | 37,051,000 | 36,965,504 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 24,086,492 | 24,000,996 | 24,086,492 | 24,000,996 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 128,947,507 | 128,084,302 | 12,894.75 | 12,808.43 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 3,779,023 | 3,692,702 | 118,094.47 | 115,396.94 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 788,522 | 703,047 | 24,641.31 | 21,970.22 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 184,953 | 99,457 | 184,953 | 99,457 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 665,700 | 580,225 | 20,803.12 | 18,132.03 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 184,297 | 98,801 | 184,297 | 98,801 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,208,738 | 3,122,272 | 100,273.06 | 97,571 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 24,086,497 | 24,001,001 | 24,086,497 | 24,001,001 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 37,051,008 | 36,965,512 | 37,051,008 | 36,965,512 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 37,040,483 | 36,954,873 | 3,704.05 | 3,695.49 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 37,120,566 | 37,034,956 | 3,712.06 | 3,703.50 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,033 | 99,537 | 185,033 | 99,537 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,306 | 98,810 | 184,306 | 98,810 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 190,446 | 104,462 | 190,446 | 104,462 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,314,367 | 4,228,015 | 134,823.97 | 132,125.47 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 603,875 | 517,891 | 603,875 | 517,891 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 604,389 | 518,405 | 604,389 | 518,405 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 96,235 | 11,009 | 96,235 | 11,009 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 37,189,791 | 37,104,181 | 3,718.98 | 3,710.42 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,832,781 | 1,747,316 | 57,274.41 | 54,603.62 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 96,244 | 11,018 | 96,244 | 11,018 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 399,001 | 311,402 | 399,001 | 311,402 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 297,692,284 | 295,962,507 | 29,769.23 | 29,596.25 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 697,607 | 611,286 | 697,607 | 611,286 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,110 | 104,126 | 190,110 | 104,126 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 95,309 | 10,083 | 95,309 | 10,083 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 703,939 | 617,618 | 703,939 | 617,618 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 183,750 | 97,766 | 183,750 | 97,766 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,200,350 | 3,114,029 | 100,010.94 | 97,313.41 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 37,089,801 | 37,004,191 | 3,708.98 | 3,700.42 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 283,882 | 198,386 | 283,882 | 198,386 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 414,619,250 | 414,533,754 | 414,619,250 | 414,533,754 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 414,719,192 | 414,633,696 | 414,719,192 | 414,633,696 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 130,710,605 | 130,625,109 | 130,710,605 | 130,625,109 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,783,508,487 | 6,775,049,034 | 67,835.08 | 67,750.49 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,713,191 | 5,626,870 | 178,537.22 | 175,839.69 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 899,728 | 814,253 | 28,116.50 | 25,445.41 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 185,940 | 100,444 | 185,940 | 100,444 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 691,711 | 606,236 | 21,615.97 | 18,944.88 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 185,200 | 99,704 | 185,200 | 99,704 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,841,925 | 3,755,459 | 120,060.16 | 117,358.09 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 130,710,610 | 130,625,114 | 130,710,610 | 130,625,114 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 414,719,200 | 414,633,704 | 414,719,200 | 414,633,704 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 414,618,675 | 414,533,065 | 4,146.19 | 4,145.33 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 415,418,758 | 415,333,148 | 4,154.19 | 4,153.33 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,020 | 100,524 | 186,020 | 100,524 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,209 | 99,713 | 185,209 | 99,713 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,100 | 107,116 | 193,100 | 107,116 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,711,878 | 6,625,526 | 209,746.19 | 207,047.69 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 766,742 | 680,758 | 766,742 | 680,758 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,068,546 | 982,093 | 1,068,546 | 982,093 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,235 | 11,009 | 96,235 | 11,009 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 416,117,983 | 416,032,373 | 4,161.18 | 4,160.32 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,641,576 | 2,556,111 | 82,549.25 | 79,878.47 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,244 | 11,018 | 96,244 | 11,018 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 399,001 | 311,402 | 399,001 | 311,402 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,404,244,085 | 6,387,291,953 | 64,042.44 | 63,872.92 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,831 | 594,847 | 680,831 | 594,847 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,263 | 106,279 | 192,263 | 106,279 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,309 | 10,083 | 95,309 | 10,083 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 848,153 | 762,169 | 848,153 | 762,169 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 184,656 | 98,672 | 184,656 | 98,672 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,838,054 | 3,751,733 | 119,939.19 | 117,241.66 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 415,117,993 | 415,032,383 | 4,151.18 | 4,150.32 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 95,078 | 10,188 | 95,078 | 10,188 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,944 | 86,054 | 5,342 | 2,689.19 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 97,069 | 12,179 | 97,069 | 12,179 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 95,365 | 10,475 | 95,365 | 10,475 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 95,026 | 10,136 | 95,026 | 10,136 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 123,047 | 38,157 | 2,412.69 | 748.18 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 147,927 | 63,037 | 1,479.27 | 630.37 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,040 | 38,150 | 2,412.55 | 748.04 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 147,920 | 63,030 | 1,479.20 | 630.30 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,062 | 38,172 | 2,412.98 | 748.47 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 147,942 | 63,052 | 1,479.42 | 630.52 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 96,007 | 11,117 | 96,007 | 11,117 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,635 | 27,745 | 3,519.84 | 867.03 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 146,124 | 61,234 | 1,461.24 | 612.34 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 111,969 | 27,079 | 3,499.03 | 846.22 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,145 | 17,255 | 3,192.03 | 539.22 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 96,908 | 12,018 | 96,908 | 12,018 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 96,623 | 11,733 | 96,623 | 11,733 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 145,907 | 61,017 | 1,459.07 | 610.17 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,054 | 27,164 | 3,501.69 | 848.88 |
| history-ring | retained | 100 | len | 1 / call | 1 | 95,033 | 10,143 | 95,033 | 10,143 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 95,145 | 10,255 | 95,145 | 10,255 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 587,745 | 502,351 | 5,877.45 | 5,023.51 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 323,733 | 238,211 | 10,116.66 | 7,444.09 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,529 | 93,007 | 178,529 | 93,007 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 96,376 | 11,486 | 96,376 | 11,486 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,319 | 17,429 | 3,197.47 | 544.66 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,882 | 13,992 | 12,360.25 | 1,749 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 95,198 | 10,308 | 95,198 | 10,308 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,060 | 262,170 | 10,845.62 | 8,192.81 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,431 | 92,541 | 177,431 | 92,541 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,365 | 10,475 | 95,365 | 10,475 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,737,469 | 2,652,579 | 547.38 | 530.41 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,377,189 | 5,292,299 | 537.72 | 529.23 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,737,462 | 2,652,572 | 547.38 | 530.41 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,377,182 | 5,292,292 | 537.72 | 529.23 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,737,484 | 2,652,594 | 547.39 | 530.41 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,377,204 | 5,292,314 | 537.72 | 529.23 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,007 | 11,117 | 96,007 | 11,117 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 192,997 | 108,107 | 6,031.16 | 3,378.34 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,286,286 | 5,201,396 | 528.63 | 520.14 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 111,969 | 27,079 | 3,499.03 | 846.22 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,420 | 97,530 | 5,700.62 | 3,047.81 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,270 | 92,380 | 177,270 | 92,380 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 176,985 | 92,095 | 176,985 | 92,095 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,177,169 | 5,092,279 | 517.72 | 509.23 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,416 | 107,526 | 6,013 | 3,360.19 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 95,153 | 10,263 | 95,153 | 10,263 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 95,145 | 10,255 | 95,145 | 10,255 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,467,459 | 43,759,701 | 4,546.75 | 4,375.97 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 488,001 | 402,479 | 15,250.03 | 12,577.47 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 347,942 | 262,420 | 347,942 | 262,420 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 96,376 | 11,486 | 96,376 | 11,486 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,594 | 97,704 | 5,706.06 | 3,053.25 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,882 | 93,992 | 22,360.25 | 11,749 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 95,198 | 10,308 | 95,198 | 10,308 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,920 | 1,313,030 | 43,685 | 41,032.19 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,793 | 172,903 | 257,793 | 172,903 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,365 | 10,475 | 95,365 | 10,475 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,260,595 | 26,175,705 | 525.20 | 523.50 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,503,023 | 52,418,133 | 525.03 | 524.18 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,260,588 | 26,175,698 | 525.20 | 523.50 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,503,016 | 52,418,126 | 525.03 | 524.18 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,260,610 | 26,175,720 | 525.20 | 523.50 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,503,038 | 52,418,148 | 525.03 | 524.18 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,007 | 11,117 | 96,007 | 11,117 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,359 | 188,469 | 8,542.47 | 5,889.66 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,602,120 | 51,517,230 | 516.02 | 515.17 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 111,969 | 27,079 | 3,499.03 | 846.22 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,341 | 177,451 | 8,198.16 | 5,545.34 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,632 | 172,742 | 257,632 | 172,742 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,347 | 172,457 | 257,347 | 172,457 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,503,003 | 50,418,113 | 505.03 | 504.18 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,778 | 187,888 | 8,524.31 | 5,871.50 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 95,153 | 10,263 | 95,153 | 10,263 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 95,145 | 10,255 | 95,145 | 10,255 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 95,154 | 10,264 | 95,154 | 10,264 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 484,765,805 | 468,030,111 | 4,847.66 | 4,680.30 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 647,234 | 561,712 | 20,226.06 | 17,553.50 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,529 | 253,007 | 338,529 | 253,007 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 96,376 | 11,486 | 96,376 | 11,486 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,515 | 177,625 | 8,203.59 | 5,550.78 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,882 | 93,992 | 22,360.25 | 11,749 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 95,944 | 10,832 | 95,944 | 10,832 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,537 | 166,311 | 7,860.53 | 5,197.22 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 177,752 | 92,640 | 177,752 | 92,640 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 96,120 | 11,008 | 96,120 | 11,008 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 95,892 | 10,780 | 95,892 | 10,780 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 208,842 | 123,730 | 4,094.94 | 2,426.08 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 238,730 | 153,618 | 2,387.30 | 1,536.18 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,835 | 123,723 | 4,094.80 | 2,425.94 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,723 | 153,611 | 2,387.23 | 1,536.11 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,853 | 123,732 | 4,095.16 | 2,426.12 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,741 | 153,620 | 2,387.41 | 1,536.20 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 176,899 | 91,673 | 176,899 | 91,673 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,679 | 111,453 | 6,146.22 | 3,482.91 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 237,152 | 151,926 | 2,371.52 | 1,519.26 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,101 | 110,875 | 6,128.16 | 3,464.84 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,693 | 99,473 | 5,771.66 | 3,108.53 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 177,487 | 92,375 | 177,487 | 92,375 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 177,427 | 92,201 | 177,427 | 92,201 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,710 | 151,598 | 2,367.10 | 1,515.98 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,098 | 110,872 | 6,128.06 | 3,464.75 |
| history-ring | stable | 100 | len | 1 / call | 1 | 95,899 | 10,787 | 95,899 | 10,787 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 95,900 | 10,788 | 95,900 | 10,788 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 95,909 | 10,797 | 95,909 | 10,797 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 722,904 | 637,174 | 7,229.04 | 6,371.74 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,202 | 389,344 | 14,850.06 | 12,167 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,197 | 253,453 | 339,197 | 253,453 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 177,268 | 92,042 | 177,268 | 92,042 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,867 | 99,647 | 5,777.09 | 3,113.97 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,705 | 94,492 | 22,463.12 | 11,811.50 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 96,178 | 10,952 | 96,178 | 10,952 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 343,994 | 258,768 | 10,749.81 | 8,086.50 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,251 | 93,025 | 178,251 | 93,025 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,345 | 11,119 | 96,345 | 11,119 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 96,126 | 10,900 | 96,126 | 10,900 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,324,737 | 3,239,511 | 664.81 | 647.77 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,390,625 | 6,305,399 | 639.06 | 630.54 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,324,730 | 3,239,504 | 664.81 | 647.77 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,390,618 | 6,305,392 | 639.06 | 630.54 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,324,527 | 3,239,415 | 664.77 | 647.75 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,390,415 | 6,305,303 | 639.04 | 630.53 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,899 | 91,673 | 176,899 | 91,673 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 276,953 | 191,727 | 8,654.78 | 5,991.47 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,299,722 | 6,214,496 | 629.97 | 621.45 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,101 | 110,875 | 6,128.16 | 3,464.84 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,405 | 179,179 | 8,262.66 | 5,599.34 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 177,986 | 92,760 | 177,986 | 92,760 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,701 | 92,475 | 177,701 | 92,475 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,190,605 | 6,105,379 | 619.06 | 610.54 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,372 | 191,146 | 8,636.62 | 5,973.31 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 96,133 | 10,907 | 96,133 | 10,907 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 96,125 | 10,899 | 96,125 | 10,899 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 96,134 | 10,908 | 96,134 | 10,908 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,574,381 | 43,859,563 | 4,557.44 | 4,385.96 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 638,743 | 552,885 | 19,960.72 | 17,277.66 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 507,730 | 421,872 | 507,730 | 421,872 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 177,268 | 92,042 | 177,268 | 92,042 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,579 | 179,353 | 8,268.09 | 5,604.78 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,820 | 94,708 | 22,477.50 | 11,838.50 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 96,178 | 10,952 | 96,178 | 10,952 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,214 | 826,988 | 28,506.69 | 25,843.38 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,525 | 173,299 | 258,525 | 173,299 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,345 | 11,119 | 96,345 | 11,119 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 96,126 | 10,900 | 96,126 | 10,900 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,404,047 | 31,318,821 | 628.07 | 626.36 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,628,915 | 62,543,689 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,404,040 | 31,318,814 | 628.07 | 626.36 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,628,908 | 62,543,682 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,403,837 | 31,318,725 | 628.06 | 626.36 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,628,705 | 62,543,593 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,899 | 91,673 | 176,899 | 91,673 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,227 | 192,001 | 8,663.34 | 6,000.03 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,728,012 | 61,642,786 | 617.28 | 616.43 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,101 | 110,875 | 6,128.16 | 3,464.84 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,174 | 178,948 | 8,255.44 | 5,592.12 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,260 | 173,034 | 258,260 | 173,034 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 257,975 | 172,749 | 257,975 | 172,749 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,628,895 | 60,543,669 | 606.29 | 605.44 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,646 | 191,420 | 8,645.19 | 5,981.88 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 96,133 | 10,907 | 96,133 | 10,907 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 96,125 | 10,899 | 96,125 | 10,899 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 96,134 | 10,908 | 96,134 | 10,908 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 493,879,240 | 477,073,830 | 4,938.79 | 4,770.74 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 717,883 | 632,025 | 22,433.84 | 19,750.78 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,422 | 413,564 | 499,422 | 413,564 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 177,268 | 92,042 | 177,268 | 92,042 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,348 | 179,122 | 8,260.88 | 5,597.56 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,820 | 94,708 | 22,477.50 | 11,838.50 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 114,516 | 29,242 | 114,516 | 29,242 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 189,034 | 103,760 | 1,890.34 | 1,037.60 |
| map | retained | 100 | any_first | 1 / entries | 1 | 114,545 | 29,271 | 114,545 | 29,271 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 189,955 | 104,681 | 1,899.55 | 1,046.81 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,342,578 | 1,256,816 | 13,425.78 | 12,568.16 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 640,023 | 554,261 | 20,000.72 | 17,320.66 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 140,412 | 55,138 | 5,616.48 | 2,205.52 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 100,245 | 14,971 | 100,245 | 14,971 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 103,296 | 18,022 | 103,296 | 18,022 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,907,747 | 4,820,086 | 49,077.47 | 48,200.86 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,854,200 | 4,768,438 | 48,542 | 47,684.38 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 124,576 | 39,302 | 4,983.04 | 1,572.08 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 134,295 | 49,021 | 5,371.80 | 1,960.84 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 211,607 | 125,845 | 211,607 | 125,845 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 114,577 | 28,815 | 114,577 | 28,815 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,274 | 1,278,512 | 42,633.56 | 39,953.50 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,559 | 1,286,797 | 42,892.47 | 40,212.41 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,676,448 | 1,590,686 | 52,389 | 49,708.94 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,571,719 | 2,484,058 | 25,717.19 | 24,840.58 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,519,129 | 2,433,367 | 25,191.29 | 24,333.67 |
| map | retained | 100 | find_first | 1 / entries | 1 | 114,535 | 29,261 | 114,535 | 29,261 |
| map | retained | 100 | find_last | 100 / entries | 1 | 189,691 | 104,417 | 1,896.91 | 1,044.17 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 149,604 | 64,330 | 2,933.41 | 1,261.37 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 189,838 | 104,564 | 1,898.38 | 1,045.64 |
| map | retained | 100 | first | 1 / calls | 1 | 115,035 | 29,761 | 115,035 | 29,761 |
| map | retained | 100 | fold | 100 / entries | 1 | 197,862 | 112,588 | 1,978.62 | 1,125.88 |
| map | retained | 100 | for_each | 100 / entries | 1 | 190,022 | 104,748 | 1,900.22 | 1,047.48 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,741,984 | 4,654,336 | 47,419.84 | 46,543.36 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 333,422 | 248,148 | 10,419.44 | 7,754.62 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 100,703 | 15,429 | 100,703 | 15,429 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 100,563 | 15,289 | 100,563 | 15,289 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 103,238 | 17,964 | 103,238 | 17,964 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 103,361 | 18,087 | 103,361 | 18,087 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 207,230 | 121,468 | 207,230 | 121,468 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 210,770 | 125,008 | 210,770 | 125,008 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 134,462 | 49,188 | 5,378.48 | 1,967.52 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 191,780 | 106,506 | 1,917.80 | 1,065.06 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 134,534 | 49,260 | 4,204.19 | 1,539.38 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 140,323 | 55,049 | 4,385.09 | 1,720.28 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 201,473 | 116,199 | 2,014.73 | 1,161.99 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 144,505 | 59,231 | 4,515.78 | 1,850.97 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 159,027 | 73,753 | 1,590.27 | 737.53 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 122,637 | 37,363 | 3,832.41 | 1,167.59 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 131,016 | 45,742 | 5,240.64 | 1,829.68 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 125,661 | 40,387 | 5,026.44 | 1,615.48 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 166,901 | 81,627 | 1,669.01 | 816.27 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 130,871 | 45,597 | 4,089.72 | 1,424.91 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 125,605 | 40,331 | 5,024.20 | 1,613.24 |
| map | retained | 100 | last | 1 / calls | 1 | 117,375 | 32,101 | 117,375 | 32,101 |
| map | retained | 100 | len | 1 / calls | 1 | 95,269 | 10,379 | 95,269 | 10,379 |
| map | retained | 100 | new | 1 / calls | 1 | 243,248 | 155,998 | 243,248 | 155,998 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,200 | 131,438 | 217,200 | 131,438 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,094 | 124,332 | 210,094 | 124,332 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,736,854 | 4,651,420 | 47,368.54 | 46,514.20 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 206,540 | 120,778 | 206,540 | 120,778 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,080 | 124,318 | 210,080 | 124,318 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 145,376 | 60,102 | 5,815.04 | 2,404.08 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 139,291 | 54,017 | 5,571.64 | 2,160.68 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 131,268 | 45,994 | 5,250.72 | 1,839.76 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 125,431 | 40,157 | 5,017.24 | 1,606.28 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 144,174 | 58,900 | 5,766.96 | 2,356 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 138,332 | 53,058 | 5,533.28 | 2,122.32 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 290,426 | 204,664 | 290,426 | 204,664 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 114,564 | 28,802 | 114,564 | 28,802 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 211,560 | 125,798 | 211,560 | 125,798 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 114,522 | 28,760 | 114,522 | 28,760 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,172,912 | 4,087,150 | 41,729.12 | 40,871.50 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 962,670 | 876,908 | 30,083.44 | 27,403.38 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 127,972 | 42,698 | 3,999.12 | 1,334.31 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 140,099 | 54,825 | 4,378.09 | 1,713.28 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 127,486 | 42,212 | 3,983.94 | 1,319.12 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 127,476 | 42,202 | 3,983.62 | 1,318.81 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 139,201 | 53,927 | 4,350.03 | 1,685.22 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 139,068 | 53,794 | 4,345.88 | 1,681.06 |
| map | retained | 100 | storage | 1 / calls | 1 | 94,337 | 9,447 | 94,337 | 9,447 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 207,660 | 121,898 | 207,660 | 121,898 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 210,801 | 125,039 | 210,801 | 125,039 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,041 | 205,279 | 291,041 | 205,279 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 114,538 | 28,776 | 114,538 | 28,776 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 290,815 | 205,053 | 290,815 | 205,053 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 114,547 | 28,785 | 114,547 | 28,785 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,676,232 | 1,590,470 | 52,382.25 | 49,702.19 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 289,928 | 204,654 | 2,899.28 | 2,046.54 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 166,178 | 80,904 | 5,193.06 | 2,528.25 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 124,097 | 38,823 | 4,963.88 | 1,552.92 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 133,969 | 48,695 | 5,358.76 | 1,947.80 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 211,611 | 125,849 | 211,611 | 125,849 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,367 | 143,605 | 229,367 | 143,605 |
| map | retained | 100 | values_full | 100 / entries | 1 | 190,846 | 105,572 | 1,908.46 | 1,055.72 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 133,940 | 48,666 | 4,185.62 | 1,520.81 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 133,822 | 48,548 | 5,352.88 | 1,941.92 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 193,857 | 108,583 | 193,857 | 108,583 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,719,149 | 9,633,875 | 971.91 | 963.39 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 193,886 | 108,612 | 193,886 | 108,612 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,809,170 | 9,723,896 | 980.92 | 972.39 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 155,690,775 | 154,833,155 | 15,569.08 | 15,483.32 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 1,174,247 | 1,088,485 | 36,695.22 | 34,015.16 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 632,652 | 547,378 | 19,770.38 | 17,105.56 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 344,879 | 259,605 | 344,879 | 259,605 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 342,426 | 257,152 | 342,426 | 257,152 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 499,539,775 | 499,452,120 | 49,953.98 | 49,945.21 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 517,942,371 | 517,084,751 | 51,794.24 | 51,708.48 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 453,311 | 368,037 | 14,165.97 | 11,501.16 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 626,388 | 541,114 | 19,574.62 | 16,909.81 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 692,828 | 607,066 | 692,828 | 607,066 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 358,471 | 272,709 | 358,471 | 272,709 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 3,434,990 | 3,349,228 | 107,343.44 | 104,663.38 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,151,512 | 2,065,750 | 67,234.75 | 64,554.69 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 2,313,013 | 2,227,251 | 72,281.66 | 69,601.59 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 252,471,148 | 252,383,493 | 25,247.11 | 25,238.35 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 266,109,950 | 265,252,330 | 26,610.99 | 26,525.23 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 193,876 | 108,602 | 193,876 | 108,602 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,799,006 | 9,713,732 | 979.90 | 971.37 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,437,516 | 5,352,242 | 1,087.29 | 1,070.23 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,799,153 | 9,713,879 | 979.92 | 971.39 |
| map | retained | 10,000 | first | 1 / calls | 1 | 194,376 | 109,102 | 194,376 | 109,102 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,618,968 | 10,533,694 | 1,061.90 | 1,053.37 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,888,428 | 9,803,154 | 988.84 | 980.32 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 499,781,029 | 499,693,337 | 49,978.10 | 49,969.33 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,341,493 | 1,256,364 | 41,921.66 | 39,261.38 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 425,328 | 340,054 | 425,328 | 340,054 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 425,194 | 339,920 | 425,194 | 339,920 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 342,365 | 257,091 | 342,365 | 257,091 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 342,482 | 257,208 | 342,482 | 257,208 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 690,680 | 604,918 | 690,680 | 604,918 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 697,519 | 611,757 | 697,519 | 611,757 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,280 | 10,390 | 95,280 | 10,390 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 626,611 | 541,337 | 19,581.59 | 16,916.78 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,008,986 | 9,923,712 | 1,000.90 | 992.37 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 303,645 | 218,371 | 9,488.91 | 6,824.09 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 571,817 | 486,543 | 17,869.28 | 15,204.47 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,393,277 | 10,308,003 | 1,039.33 | 1,030.80 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 568,595 | 483,321 | 17,768.59 | 15,103.78 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,921,276 | 6,836,002 | 692.13 | 683.60 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 290,456 | 205,182 | 9,076.75 | 6,411.94 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 484,900 | 399,626 | 15,153.12 | 12,488.31 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 454,531 | 369,257 | 14,204.09 | 11,539.28 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,201,258 | 7,115,984 | 720.13 | 711.60 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 395,926 | 310,652 | 12,372.69 | 9,707.88 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 454,657 | 369,383 | 14,208.03 | 11,543.22 |
| map | retained | 10,000 | last | 1 / calls | 1 | 362,443 | 277,169 | 362,443 | 277,169 |
| map | retained | 10,000 | len | 1 / calls | 1 | 95,278 | 10,388 | 95,278 | 10,388 |
| map | retained | 10,000 | new | 1 / calls | 1 | 243,303 | 156,009 | 243,303 | 156,009 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 294,505 | 208,743 | 294,505 | 208,743 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 532,697 | 446,935 | 532,697 | 446,935 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 527,438,022 | 525,698,525 | 52,743.80 | 52,569.85 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 689,990 | 604,228 | 689,990 | 604,228 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 696,829 | 611,067 | 696,829 | 611,067 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 663,080 | 577,806 | 20,721.25 | 18,056.44 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 631,987 | 546,713 | 19,749.59 | 17,084.78 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 485,256 | 399,982 | 15,164.25 | 12,499.44 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 454,432 | 369,158 | 14,201 | 11,536.19 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 661,876 | 576,602 | 20,683.62 | 18,018.81 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 631,019 | 545,745 | 19,719.34 | 17,054.53 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,281 | 443,519 | 529,281 | 443,519 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 358,750 | 272,988 | 358,750 | 272,988 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 692,781 | 607,019 | 692,781 | 607,019 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 358,416 | 272,654 | 358,416 | 272,654 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 497,173,425 | 496,315,805 | 49,717.34 | 49,631.58 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,935,866 | 1,850,104 | 60,495.81 | 57,815.75 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 397,678 | 312,404 | 12,427.44 | 9,762.62 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 571,331 | 486,057 | 17,854.09 | 15,189.28 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 397,192 | 311,918 | 12,412.25 | 9,747.44 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 397,182 | 311,908 | 12,411.94 | 9,747.12 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 570,695 | 485,421 | 17,834.22 | 15,169.41 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 570,300 | 485,026 | 17,821.88 | 15,157.06 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 94,337 | 9,447 | 94,337 | 9,447 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 691,111 | 605,349 | 691,111 | 605,349 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 697,551 | 611,789 | 697,551 | 611,789 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 609,894 | 524,132 | 609,894 | 524,132 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 358,736 | 272,974 | 358,736 | 272,974 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 609,671 | 523,909 | 609,671 | 523,909 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 358,734 | 272,972 | 358,734 | 272,972 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,319,629 | 2,233,867 | 72,488.41 | 69,808.34 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,789,334 | 19,704,060 | 1,978.93 | 1,970.41 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 335,289 | 250,015 | 10,477.78 | 7,812.97 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 452,803 | 367,529 | 14,150.09 | 11,485.28 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 625,835 | 540,561 | 19,557.34 | 16,892.53 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 692,832 | 607,070 | 692,832 | 607,070 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 720,010 | 634,248 | 720,010 | 634,248 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,958,552 | 9,873,278 | 995.86 | 987.33 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 303,051 | 217,777 | 9,470.34 | 6,805.53 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 625,898 | 540,624 | 19,559.31 | 16,894.50 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 192,687 | 107,413 | 192,687 | 107,413 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,311,457 | 95,226,183 | 953.11 | 952.26 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 192,716 | 107,442 | 192,716 | 107,442 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,211,478 | 96,126,204 | 962.11 | 961.26 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,785,421,065 | 2,777,016,389 | 27,854.21 | 27,770.16 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,943,552 | 1,857,790 | 60,736 | 58,055.94 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 798,108 | 712,834 | 24,940.88 | 22,276.06 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 350,922 | 265,648 | 350,922 | 265,648 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 344,006 | 258,732 | 344,006 | 258,732 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,042,643,878 | 5,042,556,223 | 50,426.44 | 50,425.56 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,611,397,304 | 5,602,992,628 | 56,113.97 | 56,029.93 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 537,885 | 452,611 | 16,808.91 | 14,144.09 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 791,086 | 705,812 | 24,721.44 | 22,056.62 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 707,908 | 622,146 | 707,908 | 622,146 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 355,474 | 269,712 | 355,474 | 269,712 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,490 | 8,977,728 | 283,234.06 | 280,554 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,819 | 2,215,057 | 71,900.59 | 69,220.53 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,950,512 | 2,864,750 | 92,203.50 | 89,523.44 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,561,701,993 | 2,561,614,338 | 25,617.02 | 25,616.14 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,090,682,956 | 3,082,278,280 | 30,906.83 | 30,822.78 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 192,706 | 107,432 | 192,706 | 107,432 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,111,314 | 96,026,040 | 961.11 | 960.26 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,514,959 | 52,429,685 | 1,050.28 | 1,048.57 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,111,461 | 96,026,187 | 961.11 | 960.26 |
| map | retained | 100,000 | first | 1 / calls | 1 | 193,206 | 107,932 | 193,206 | 107,932 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,311,276 | 104,226,002 | 1,043.11 | 1,042.26 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,010,736 | 96,925,462 | 970.11 | 969.25 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,043,613,359 | 5,043,525,667 | 50,436.13 | 50,435.26 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,538,713 | 4,453,584 | 141,834.78 | 139,174.50 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 431,371 | 346,097 | 431,371 | 346,097 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 431,237 | 345,963 | 431,237 | 345,963 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 343,945 | 258,671 | 343,945 | 258,671 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 344,062 | 258,788 | 344,062 | 258,788 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 706,528 | 620,766 | 706,528 | 620,766 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 692,082 | 606,320 | 692,082 | 606,320 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,280 | 10,390 | 95,280 | 10,390 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 791,309 | 706,035 | 24,728.41 | 22,063.59 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,211,294 | 98,126,020 | 982.11 | 981.26 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 373,474 | 288,200 | 11,671.06 | 9,006.25 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,281 | 579,007 | 20,758.78 | 18,093.97 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,893,435 | 101,808,161 | 1,018.93 | 1,018.08 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 587,529 | 502,255 | 18,360.28 | 15,695.47 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,417,216 | 67,331,942 | 674.17 | 673.32 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 281,936 | 196,662 | 8,810.50 | 6,145.69 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 578,330 | 493,056 | 18,072.81 | 15,408 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 539,035 | 453,761 | 16,844.84 | 14,180.03 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,012,315 | 69,927,041 | 700.12 | 699.27 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,116 | 408,842 | 15,441.12 | 12,776.31 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 539,231 | 453,957 | 16,850.97 | 14,186.16 |
| map | retained | 100,000 | last | 1 / calls | 1 | 365,984 | 280,710 | 365,984 | 280,710 |
| map | retained | 100,000 | len | 1 / calls | 1 | 95,278 | 10,388 | 95,278 | 10,388 |
| map | retained | 100,000 | new | 1 / calls | 1 | 243,303 | 156,009 | 243,303 | 156,009 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 290,593 | 204,831 | 290,593 | 204,831 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,321 | 450,559 | 536,321 | 450,559 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,910,126,340 | 6,893,071,584 | 69,101.26 | 68,930.72 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 705,838 | 620,076 | 705,838 | 620,076 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,392 | 605,630 | 691,392 | 605,630 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 836,510 | 751,236 | 26,140.94 | 23,476.12 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 796,561 | 711,287 | 24,892.53 | 22,227.72 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 579,636 | 494,362 | 18,113.62 | 15,448.81 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 538,936 | 453,662 | 16,841.75 | 14,176.94 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 836,237 | 750,963 | 26,132.41 | 23,467.59 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 795,503 | 710,229 | 24,859.47 | 22,194.66 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 544,745 | 458,983 | 544,745 | 458,983 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 355,753 | 269,991 | 355,753 | 269,991 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 707,861 | 622,099 | 707,861 | 622,099 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 355,419 | 269,657 | 355,419 | 269,657 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,882,326,142 | 5,873,921,466 | 58,823.26 | 58,739.21 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,025,579 | 1,939,817 | 63,299.34 | 60,619.28 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 491,816 | 406,542 | 15,369.25 | 12,704.44 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 664,771 | 579,497 | 20,774.09 | 18,109.28 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,330 | 406,056 | 15,354.06 | 12,689.25 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,320 | 406,046 | 15,353.75 | 12,688.94 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,159 | 577,885 | 20,723.72 | 18,058.91 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 663,740 | 578,466 | 20,741.88 | 18,077.06 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 94,337 | 9,447 | 94,337 | 9,447 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 706,959 | 621,197 | 706,959 | 621,197 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 692,114 | 606,352 | 692,114 | 606,352 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 625,417 | 539,655 | 625,417 | 539,655 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,226 | 270,464 | 356,226 | 270,464 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,135 | 539,373 | 625,135 | 539,373 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 355,737 | 269,975 | 355,737 | 269,975 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,957,147 | 2,871,385 | 92,410.84 | 89,730.78 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,011,642 | 195,926,368 | 1,960.12 | 1,959.26 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 405,118 | 319,844 | 12,659.94 | 9,995.12 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 537,377 | 452,103 | 16,793.03 | 14,128.22 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 790,763 | 705,489 | 24,711.34 | 22,046.53 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 707,912 | 622,150 | 707,912 | 622,150 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 711,576 | 625,814 | 711,576 | 625,814 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,710,860 | 97,625,586 | 977.11 | 976.26 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 372,880 | 287,606 | 11,652.50 | 8,987.69 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 790,596 | 705,322 | 24,706.12 | 22,041.31 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 204,276 | 118,663 | 204,276 | 118,663 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 281,578 | 195,965 | 2,815.78 | 1,959.65 |
| map | stable | 100 | any_first | 1 / entries | 1 | 204,305 | 118,692 | 204,305 | 118,692 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 282,499 | 196,886 | 2,824.99 | 1,968.86 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,487,535 | 1,401,434 | 14,875.35 | 14,014.34 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 846,895 | 760,794 | 26,465.47 | 23,774.81 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 230,868 | 145,255 | 9,234.72 | 5,810.20 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 110,093 | 24,480 | 110,093 | 24,480 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 113,144 | 27,531 | 113,144 | 27,531 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,372,232 | 5,284,232 | 53,722.32 | 52,842.32 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,322,864 | 5,236,763 | 53,228.64 | 52,367.63 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 215,208 | 129,595 | 8,608.32 | 5,183.80 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 224,751 | 139,138 | 8,990.04 | 5,565.52 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,537 | 295,436 | 381,537 | 295,436 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 124,589 | 38,488 | 124,589 | 38,488 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,977 | 1,660,876 | 54,593.03 | 51,902.38 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,755,262 | 1,669,161 | 54,851.94 | 52,161.28 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,056,832 | 1,970,731 | 64,276 | 61,585.34 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,694,943 | 2,606,943 | 26,949.43 | 26,069.43 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,644,626 | 2,558,525 | 26,446.26 | 25,585.25 |
| map | stable | 100 | find_first | 1 / entries | 1 | 204,295 | 118,682 | 204,295 | 118,682 |
| map | stable | 100 | find_last | 100 / entries | 1 | 282,235 | 196,622 | 2,822.35 | 1,966.22 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 240,756 | 155,143 | 4,720.71 | 3,042.02 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 282,382 | 196,769 | 2,823.82 | 1,967.69 |
| map | stable | 100 | first | 1 / calls | 1 | 204,795 | 119,182 | 204,795 | 119,182 |
| map | stable | 100 | fold | 100 / entries | 1 | 290,406 | 204,793 | 2,904.06 | 2,047.93 |
| map | stable | 100 | for_each | 100 / entries | 1 | 282,566 | 196,953 | 2,825.66 | 1,969.53 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,175,323 | 5,087,323 | 51,753.23 | 50,873.23 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 667,158 | 581,545 | 20,848.69 | 18,173.28 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 190,655 | 105,042 | 190,655 | 105,042 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 190,515 | 104,902 | 190,515 | 104,902 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 113,086 | 27,473 | 113,086 | 27,473 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 113,209 | 27,596 | 113,209 | 27,596 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 377,056 | 290,955 | 377,056 | 290,955 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 380,596 | 294,495 | 380,596 | 294,495 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 96,176 | 11,064 | 96,176 | 11,064 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 224,918 | 139,305 | 8,996.72 | 5,572.20 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 284,324 | 198,711 | 2,843.24 | 1,987.11 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 224,990 | 139,377 | 7,030.94 | 4,355.53 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 230,779 | 145,166 | 7,211.84 | 4,536.44 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 294,017 | 208,404 | 2,940.17 | 2,084.04 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 234,961 | 149,348 | 7,342.53 | 4,667.12 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 252,011 | 166,398 | 2,520.11 | 1,663.98 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 213,269 | 127,656 | 6,664.66 | 3,989.25 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 221,648 | 136,035 | 8,865.92 | 5,441.40 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 216,293 | 130,680 | 8,651.72 | 5,227.20 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 259,885 | 174,272 | 2,598.85 | 1,742.72 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 221,503 | 135,890 | 6,921.97 | 4,246.56 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 216,237 | 130,624 | 8,649.48 | 5,224.96 |
| map | stable | 100 | last | 1 / calls | 1 | 127,327 | 41,714 | 127,327 | 41,714 |
| map | stable | 100 | len | 1 / calls | 1 | 96,174 | 11,062 | 96,174 | 11,062 |
| map | stable | 100 | new | 1 / calls | 1 | 399,760 | 312,161 | 399,760 | 312,161 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,223 | 301,122 | 387,223 | 301,122 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,117 | 294,016 | 380,117 | 294,016 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,246,009 | 5,160,117 | 52,460.09 | 51,601.17 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 376,366 | 290,265 | 376,366 | 290,265 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 379,906 | 293,805 | 379,906 | 293,805 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 239,430 | 153,817 | 9,577.20 | 6,152.68 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 233,345 | 147,732 | 9,333.80 | 5,909.28 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 221,900 | 136,287 | 8,876 | 5,451.48 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 216,063 | 130,450 | 8,642.52 | 5,218 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 238,228 | 152,615 | 9,529.12 | 6,104.60 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 232,386 | 146,773 | 9,295.44 | 5,870.92 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 467,458 | 381,357 | 467,458 | 381,357 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 124,576 | 38,475 | 124,576 | 38,475 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,490 | 295,389 | 381,490 | 295,389 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 124,534 | 38,433 | 124,534 | 38,433 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,872,503 | 4,786,402 | 48,725.03 | 47,864.02 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,249,876 | 1,163,775 | 39,058.62 | 36,367.97 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 218,604 | 132,991 | 6,831.38 | 4,155.97 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 230,555 | 144,942 | 7,204.84 | 4,529.44 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 218,118 | 132,505 | 6,816.19 | 4,140.78 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 218,108 | 132,495 | 6,815.88 | 4,140.47 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 229,657 | 144,044 | 7,176.78 | 4,501.38 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 229,524 | 143,911 | 7,172.62 | 4,497.22 |
| map | stable | 100 | storage | 1 / calls | 1 | 95,356 | 10,130 | 95,356 | 10,130 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 377,590 | 291,489 | 377,590 | 291,489 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 380,627 | 294,526 | 380,627 | 294,526 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 468,857 | 382,756 | 468,857 | 382,756 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 124,550 | 38,449 | 124,550 | 38,449 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 468,631 | 382,530 | 468,631 | 382,530 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 124,559 | 38,458 | 124,559 | 38,458 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,056,616 | 1,970,515 | 64,269.25 | 61,578.59 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 382,472 | 296,859 | 3,824.72 | 2,968.59 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 256,634 | 171,021 | 8,019.81 | 5,344.41 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 214,729 | 129,116 | 8,589.16 | 5,164.64 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 224,425 | 138,812 | 8,977 | 5,552.48 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,541 | 295,440 | 381,541 | 295,440 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 406,246 | 320,145 | 406,246 | 320,145 |
| map | stable | 100 | values_full | 100 / entries | 1 | 283,390 | 197,777 | 2,833.90 | 1,977.77 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 224,396 | 138,783 | 7,012.38 | 4,336.97 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 224,278 | 138,665 | 8,971.12 | 5,546.60 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 207,101 | 121,488 | 207,101 | 121,488 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,129,769 | 10,044,156 | 1,012.98 | 1,004.42 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 207,130 | 121,517 | 207,130 | 121,517 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,219,790 | 10,134,177 | 1,021.98 | 1,013.42 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 171,218,784 | 170,357,774 | 17,121.88 | 17,035.78 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 1,381,015 | 1,294,914 | 43,156.72 | 40,466.06 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 167,288 | 81,675 | 5,227.75 | 2,552.34 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 118,215 | 32,602 | 118,215 | 32,602 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 115,762 | 30,149 | 115,762 | 30,149 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 595,134,672 | 595,046,656 | 59,513.47 | 59,504.67 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 613,608,968 | 612,747,958 | 61,360.90 | 61,274.80 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 148,211 | 62,598 | 4,631.59 | 1,956.19 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 161,024 | 75,411 | 5,032 | 2,356.59 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 546,242 | 460,141 | 546,242 | 460,141 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 131,967 | 45,866 | 131,967 | 45,866 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 3,929,309 | 3,843,208 | 122,790.91 | 120,100.25 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,485,831 | 2,399,730 | 77,682.22 | 74,991.56 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 2,804,555 | 2,718,454 | 87,642.34 | 84,951.69 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 296,779,315 | 296,691,299 | 29,677.93 | 29,669.13 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 309,352,641 | 308,491,631 | 30,935.26 | 30,849.16 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 207,120 | 121,507 | 207,120 | 121,507 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,209,626 | 10,124,013 | 1,020.96 | 1,012.40 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,688,056 | 5,602,443 | 1,137.38 | 1,120.26 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,209,773 | 10,124,160 | 1,020.98 | 1,012.42 |
| map | stable | 10,000 | first | 1 / calls | 1 | 207,620 | 122,007 | 207,620 | 122,007 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,029,588 | 10,943,975 | 1,102.96 | 1,094.40 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,299,048 | 10,213,435 | 1,029.90 | 1,021.34 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 594,999,146 | 594,911,104 | 59,499.91 | 59,491.11 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,626,867 | 1,541,377 | 50,839.59 | 48,168.03 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 118,764 | 33,151 | 118,764 | 33,151 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 118,634 | 33,021 | 118,634 | 33,021 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 115,701 | 30,088 | 115,701 | 30,088 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 115,814 | 30,201 | 115,814 | 30,201 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 543,975 | 457,874 | 543,975 | 457,874 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 550,814 | 464,713 | 550,814 | 464,713 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,295 | 11,082 | 96,295 | 11,082 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 161,247 | 75,634 | 5,038.97 | 2,363.56 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,419,606 | 10,333,993 | 1,041.96 | 1,033.40 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 237,585 | 151,972 | 7,424.53 | 4,749.12 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 185,757 | 100,144 | 5,804.91 | 3,129.50 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,835,567 | 10,749,954 | 1,083.56 | 1,075.00 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 182,535 | 96,922 | 5,704.22 | 3,028.81 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,372,112 | 7,286,499 | 737.21 | 728.65 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 224,572 | 138,959 | 7,017.88 | 4,342.47 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 179,804 | 94,083 | 5,618.88 | 2,940.09 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 149,435 | 63,822 | 4,669.84 | 1,994.44 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,683,764 | 7,598,151 | 768.38 | 759.82 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 170,042 | 84,429 | 5,313.81 | 2,638.41 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 149,557 | 63,944 | 4,673.66 | 1,998.25 |
| map | stable | 10,000 | last | 1 / calls | 1 | 135,879 | 50,266 | 135,879 | 50,266 |
| map | stable | 10,000 | len | 1 / calls | 1 | 96,293 | 11,080 | 96,293 | 11,080 |
| map | stable | 10,000 | new | 1 / calls | 1 | 399,807 | 312,190 | 399,807 | 312,190 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,012 | 301,911 | 388,012 | 301,911 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 386,204 | 300,103 | 386,204 | 300,103 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 601,999,326 | 600,252,824 | 60,199.93 | 60,025.28 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 543,285 | 457,184 | 543,285 | 457,184 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 550,124 | 464,023 | 550,124 | 464,023 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 362,956 | 277,235 | 11,342.38 | 8,663.59 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 331,855 | 246,242 | 10,370.47 | 7,695.06 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 180,160 | 94,439 | 5,630 | 2,951.22 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 149,336 | 63,723 | 4,666.75 | 1,991.34 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 361,752 | 276,031 | 11,304.75 | 8,625.97 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 330,895 | 245,282 | 10,340.47 | 7,665.06 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 382,684 | 296,583 | 382,684 | 296,583 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 132,246 | 46,145 | 132,246 | 46,145 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 546,195 | 460,094 | 546,195 | 460,094 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 131,912 | 45,811 | 131,912 | 45,811 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 574,843,558 | 573,982,548 | 57,484.36 | 57,398.25 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,355,159 | 2,269,058 | 73,598.72 | 70,908.06 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 171,798 | 86,185 | 5,368.69 | 2,693.28 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 185,275 | 99,662 | 5,789.84 | 3,114.44 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 171,312 | 85,699 | 5,353.50 | 2,678.09 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 171,302 | 85,689 | 5,353.19 | 2,677.78 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 184,635 | 99,022 | 5,769.84 | 3,094.44 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 184,244 | 98,631 | 5,757.62 | 3,082.22 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 95,352 | 10,139 | 95,352 | 10,139 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 544,510 | 458,409 | 544,510 | 458,409 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 550,846 | 464,745 | 550,846 | 464,745 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 383,405 | 297,304 | 383,405 | 297,304 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 132,236 | 46,135 | 132,236 | 46,135 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 383,178 | 297,077 | 383,178 | 297,077 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 132,230 | 46,129 | 132,230 | 46,129 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,810,931 | 2,724,830 | 87,841.59 | 85,150.94 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,199,954 | 20,114,341 | 2,020.00 | 2,011.43 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 269,229 | 183,616 | 8,413.41 | 5,738 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 147,703 | 62,090 | 4,615.72 | 1,940.31 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 160,471 | 74,858 | 5,014.72 | 2,339.31 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 546,246 | 460,145 | 546,246 | 460,145 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 743,861 | 657,760 | 743,861 | 657,760 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,369,172 | 10,283,559 | 1,036.92 | 1,028.36 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 236,991 | 151,378 | 7,405.97 | 4,730.56 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 160,534 | 74,921 | 5,016.69 | 2,341.28 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 205,931 | 120,318 | 205,931 | 120,318 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,521,389 | 98,435,776 | 985.21 | 984.36 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 205,960 | 120,347 | 205,960 | 120,347 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,421,410 | 99,335,797 | 994.21 | 993.36 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,951,810,120 | 2,943,372,222 | 29,518.10 | 29,433.72 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,173,237 | 2,087,136 | 67,913.66 | 65,223 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 172,744 | 87,131 | 5,398.25 | 2,722.84 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 124,258 | 38,645 | 124,258 | 38,645 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 117,342 | 31,729 | 117,342 | 31,729 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,063,852,648 | 6,063,764,632 | 60,638.53 | 60,637.65 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,208,589,686 | 6,200,151,788 | 62,085.90 | 62,001.52 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 152,785 | 67,172 | 4,774.53 | 2,099.12 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 165,722 | 80,109 | 5,178.81 | 2,503.41 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 561,322 | 475,221 | 561,322 | 475,221 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 128,970 | 42,869 | 128,970 | 42,869 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,809 | 8,671,708 | 273,681.53 | 270,990.88 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,635,138 | 2,549,037 | 82,348.06 | 79,657.41 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,444,305 | 3,358,204 | 107,634.53 | 104,943.88 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,070,253,309 | 3,070,165,293 | 30,702.53 | 30,701.65 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,163,317,450 | 3,154,879,552 | 31,633.17 | 31,548.80 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 205,950 | 120,337 | 205,950 | 120,337 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,321,246 | 99,235,633 | 993.21 | 992.36 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,167,939 | 54,082,326 | 1,083.34 | 1,081.62 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,321,393 | 99,235,780 | 993.21 | 992.36 |
| map | stable | 100,000 | first | 1 / calls | 1 | 206,450 | 120,837 | 206,450 | 120,837 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,521,208 | 107,435,595 | 1,075.21 | 1,074.36 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,220,668 | 100,135,055 | 1,002.21 | 1,001.35 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,061,003,959 | 6,060,915,917 | 60,610.04 | 60,609.16 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,624,087 | 1,538,597 | 50,752.72 | 48,081.16 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 124,807 | 39,194 | 124,807 | 39,194 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 124,677 | 39,064 | 124,677 | 39,064 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 117,281 | 31,668 | 117,281 | 31,668 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 117,394 | 31,781 | 117,394 | 31,781 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 559,823 | 473,722 | 559,823 | 473,722 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 545,377 | 459,276 | 545,377 | 459,276 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,295 | 11,082 | 96,295 | 11,082 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 165,945 | 80,332 | 5,185.78 | 2,510.38 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,421,226 | 101,335,613 | 1,014.21 | 1,013.36 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 227,414 | 141,801 | 7,106.69 | 4,431.28 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 199,817 | 114,204 | 6,244.28 | 3,568.88 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,415,325 | 105,329,712 | 1,054.15 | 1,053.30 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 203,061 | 117,448 | 6,345.66 | 3,670.25 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,021,300 | 70,935,687 | 710.21 | 709.36 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 216,052 | 130,439 | 6,751.62 | 4,076.22 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 191,697 | 106,084 | 5,990.53 | 3,315.12 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 153,939 | 68,326 | 4,810.59 | 2,135.19 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,928,357 | 73,842,744 | 739.28 | 738.43 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 189,824 | 104,211 | 5,932 | 3,256.59 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 154,131 | 68,518 | 4,816.59 | 2,141.19 |
| map | stable | 100,000 | last | 1 / calls | 1 | 139,132 | 53,525 | 139,132 | 53,525 |
| map | stable | 100,000 | len | 1 / calls | 1 | 96,293 | 11,080 | 96,293 | 11,080 |
| map | stable | 100,000 | new | 1 / calls | 1 | 399,807 | 312,190 | 399,807 | 312,190 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,100 | 297,999 | 384,100 | 297,999 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 389,828 | 303,727 | 389,828 | 303,727 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,728,752,536 | 7,711,627,943 | 77,287.53 | 77,116.28 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 559,133 | 473,032 | 559,133 | 473,032 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 544,687 | 458,586 | 544,687 | 458,586 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 454,849 | 369,236 | 14,214.03 | 11,538.62 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 416,429 | 330,816 | 13,013.41 | 10,338 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 192,723 | 107,110 | 6,022.59 | 3,347.19 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 153,840 | 68,227 | 4,807.50 | 2,132.09 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 453,437 | 367,824 | 14,169.91 | 11,494.50 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 415,379 | 329,766 | 12,980.59 | 10,305.19 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 398,148 | 312,047 | 398,148 | 312,047 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 129,249 | 43,148 | 129,249 | 43,148 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 561,275 | 475,174 | 561,275 | 475,174 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 128,915 | 42,814 | 128,915 | 42,814 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,660,218,740 | 6,651,780,842 | 66,602.19 | 66,517.81 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,386,498 | 2,300,397 | 74,578.06 | 71,887.41 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 187,536 | 101,923 | 5,860.50 | 3,185.09 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 200,315 | 114,702 | 6,259.84 | 3,584.44 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 187,050 | 101,437 | 5,845.31 | 3,169.91 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 187,040 | 101,427 | 5,845 | 3,169.59 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 198,695 | 113,082 | 6,209.22 | 3,533.81 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 199,284 | 113,671 | 6,227.62 | 3,552.22 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 95,352 | 10,139 | 95,352 | 10,139 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 560,358 | 474,257 | 560,358 | 474,257 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 545,409 | 459,308 | 545,409 | 459,308 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 398,928 | 312,827 | 398,928 | 312,827 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 129,726 | 43,625 | 129,726 | 43,625 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 398,642 | 312,541 | 398,642 | 312,541 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 129,233 | 43,132 | 129,233 | 43,132 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,450,700 | 3,364,599 | 107,834.38 | 105,143.72 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,221,574 | 199,135,961 | 1,992.22 | 1,991.36 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 259,058 | 173,445 | 8,095.56 | 5,420.16 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 152,277 | 66,664 | 4,758.66 | 2,083.25 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 165,399 | 79,786 | 5,168.72 | 2,493.31 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 561,326 | 475,225 | 561,326 | 475,225 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 735,427 | 649,326 | 735,427 | 649,326 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,920,792 | 100,835,179 | 1,009.21 | 1,008.35 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 226,820 | 141,207 | 7,088.12 | 4,412.72 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 165,232 | 79,619 | 5,163.50 | 2,488.09 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 315,714 | 230,484 | 9,866.06 | 7,202.62 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 106,311 | 21,037 | 106,311 | 21,037 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 100,540 | 15,411 | 100,540 | 15,411 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,440,714 | 1,354,913 | 45,022.31 | 42,341.03 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 211,602 | 125,902 | 211,602 | 125,902 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 330,999 | 245,769 | 10,343.72 | 7,680.28 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 106,416 | 21,142 | 106,416 | 21,142 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 101,047 | 15,918 | 101,047 | 15,918 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 239,892 | 154,763 | 2,398.92 | 1,547.63 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 238,495 | 153,366 | 2,384.95 | 1,533.66 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,790,461 | 1,704,164 | 55,951.91 | 53,255.12 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 221,589 | 135,526 | 221,589 | 135,526 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,188 | 10,298 | 95,188 | 10,298 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,147 | 27,018 | 112,147 | 27,018 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,477 | 59,348 | 4,514.91 | 1,854.62 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,377 | 103,248 | 1,883.77 | 1,032.48 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 239,953 | 154,824 | 2,399.53 | 1,548.24 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,024 | 101,895 | 1,870.24 | 1,018.95 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,469 | 153,340 | 2,384.69 | 1,533.40 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,197 | 10,307 | 95,197 | 10,307 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,039,010 | 4,953,161 | 50,390.10 | 49,531.61 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,530,926 | 2,445,125 | 79,091.44 | 76,410.16 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 125,908 | 40,063 | 125,908 | 40,063 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 325,804 | 240,104 | 325,804 | 240,104 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 111,238 | 26,109 | 111,238 | 26,109 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 244,985 | 159,591 | 244,985 | 159,591 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 234,857 | 149,463 | 234,857 | 149,463 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 217,842 | 132,713 | 2,178.42 | 1,327.13 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 259,583 | 174,454 | 2,595.83 | 1,744.54 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 232,747 | 147,353 | 232,747 | 147,353 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 91,124 | 6,234 | 91,124 | 6,234 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,703,000 | 1,617,499 | 53,218.75 | 50,546.84 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 350,061 | 264,564 | 350,061 | 264,564 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 264,494 | 179,010 | 264,494 | 179,010 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 4,242,075 | 4,156,007 | 132,564.84 | 129,875.22 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 617,934 | 531,866 | 617,934 | 531,866 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,718,285 | 1,632,784 | 53,696.41 | 51,024.50 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 350,157 | 264,660 | 350,157 | 264,660 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 344,983 | 259,499 | 344,983 | 259,499 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,198,479 | 15,112,995 | 1,519.85 | 1,511.30 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,098,197 | 15,012,713 | 1,509.82 | 1,501.27 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 2,523,077 | 2,437,008 | 78,846.16 | 76,156.50 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 863,616 | 777,175 | 863,616 | 777,175 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 95,680 | 10,549 | 95,680 | 10,549 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 359,754 | 274,270 | 359,754 | 274,270 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 381,481 | 295,997 | 11,921.28 | 9,249.91 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,951,081 | 9,865,597 | 995.11 | 986.56 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,198,540 | 15,113,056 | 1,519.85 | 1,511.31 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,850,837 | 9,765,353 | 985.08 | 976.54 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,098,171 | 15,012,687 | 1,509.82 | 1,501.27 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 95,689 | 10,558 | 95,689 | 10,558 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 539,782,147 | 538,064,522 | 53,978.21 | 53,806.45 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,262,376 | 8,176,308 | 258,199.25 | 255,509.62 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 368,180 | 282,112 | 368,180 | 282,112 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,090,910 | 1,004,842 | 1,090,910 | 1,004,842 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 358,802 | 273,318 | 358,802 | 273,318 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 580,345 | 494,951 | 580,345 | 494,951 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 493,155 | 407,785 | 493,155 | 407,785 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,608,172 | 13,522,688 | 1,360.82 | 1,352.27 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,694,404 | 17,608,920 | 1,769.44 | 1,760.89 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 309,425 | 224,042 | 309,425 | 224,042 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 91,616 | 6,485 | 91,616 | 6,485 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,508,737 | 4,423,239 | 140,898.03 | 138,226.22 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 267,445 | 181,929 | 267,445 | 181,929 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 341,774 | 256,287 | 341,774 | 256,287 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,327,108 | 12,241,036 | 385,222.12 | 382,532.38 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 695,254 | 609,196 | 695,254 | 609,196 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,524,022 | 6,438,524 | 203,875.69 | 201,203.88 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 267,550 | 182,034 | 267,550 | 182,034 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 422,272 | 336,785 | 422,272 | 336,785 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,767,383 | 149,681,896 | 1,497.67 | 1,496.82 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,767,224 | 148,681,737 | 1,487.67 | 1,486.82 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,536,154 | 2,450,085 | 79,254.81 | 76,565.16 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 854,054 | 767,633 | 854,054 | 767,633 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,664 | 10,530 | 95,664 | 10,530 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 279,771 | 194,284 | 279,771 | 194,284 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,435 | 375,948 | 14,419.84 | 11,748.38 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,286,860 | 97,201,373 | 972.87 | 972.01 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,767,444 | 149,681,957 | 1,497.67 | 1,496.82 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,287,179 | 96,201,692 | 962.87 | 962.02 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,767,198 | 148,681,711 | 1,487.67 | 1,486.82 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,673 | 10,539 | 95,673 | 10,539 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,526,251,100 | 5,509,428,880 | 55,262.51 | 55,094.29 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,568,972 | 24,482,900 | 767,780.38 | 765,090.62 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,349 | 202,262 | 288,349 | 202,262 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,738,711 | 1,652,653 | 1,738,711 | 1,652,653 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 278,930 | 193,443 | 278,930 | 193,443 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 497,674 | 412,280 | 497,674 | 412,280 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 573,744 | 488,399 | 573,744 | 488,399 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,609,291 | 134,523,804 | 1,346.09 | 1,345.24 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,339,228 | 175,253,741 | 1,753.39 | 1,752.54 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 324,201 | 238,856 | 324,201 | 238,856 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 91,600 | 6,466 | 91,600 | 6,466 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 625,043 | 539,440 | 19,532.59 | 16,857.50 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 115,909 | 30,296 | 115,909 | 30,296 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 110,665 | 25,062 | 110,665 | 25,062 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,069,752 | 1,983,578 | 64,679.75 | 61,986.81 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 389,262 | 303,088 | 389,262 | 303,088 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 664,736 | 579,133 | 20,773 | 18,097.91 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 116,023 | 30,410 | 116,023 | 30,410 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 111,024 | 25,421 | 111,024 | 25,421 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 334,071 | 248,468 | 3,340.71 | 2,484.68 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 332,669 | 247,066 | 3,326.69 | 2,470.66 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,156,577 | 2,070,147 | 67,393.03 | 64,692.09 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,185 | 304,892 | 391,185 | 304,892 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,082 | 10,961 | 96,082 | 10,961 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 122,254 | 36,651 | 122,254 | 36,651 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 234,669 | 149,066 | 7,333.41 | 4,658.31 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,356 | 196,753 | 2,823.56 | 1,967.53 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,132 | 248,529 | 3,341.32 | 2,485.29 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 280,992 | 195,389 | 2,809.92 | 1,953.89 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 332,643 | 247,040 | 3,326.43 | 2,470.40 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,091 | 10,970 | 96,091 | 10,970 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,439,788 | 5,353,612 | 54,397.88 | 53,536.12 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,990,692 | 2,904,518 | 93,459.12 | 90,766.19 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 135,679 | 49,495 | 135,679 | 49,495 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 503,125 | 416,951 | 503,125 | 416,951 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 121,068 | 35,465 | 121,068 | 35,465 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 355,434 | 269,690 | 355,434 | 269,690 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 334,337 | 248,593 | 334,337 | 248,593 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 325,966 | 240,363 | 3,259.66 | 2,403.63 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 389,636 | 304,033 | 3,896.36 | 3,040.33 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 323,819 | 238,075 | 323,819 | 238,075 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 91,898 | 6,777 | 91,898 | 6,777 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,403,976 | 1,318,356 | 43,874.25 | 41,198.62 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 123,199 | 37,593 | 123,199 | 37,593 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 117,806 | 32,077 | 117,806 | 32,077 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 5,091,918 | 5,005,738 | 159,122.44 | 156,429.31 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 642,579 | 556,279 | 642,579 | 556,279 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,443,669 | 1,358,049 | 45,114.66 | 42,439.03 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 123,304 | 37,698 | 123,304 | 37,698 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 118,408 | 32,679 | 118,408 | 32,679 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,780,023 | 15,694,294 | 1,578.00 | 1,569.43 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,679,630 | 15,593,901 | 1,567.96 | 1,559.39 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 2,999,604 | 2,913,175 | 93,737.62 | 91,036.72 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 952,504 | 865,857 | 952,504 | 865,857 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 96,663 | 11,184 | 96,663 | 11,184 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 133,080 | 47,351 | 133,080 | 47,351 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 316,556 | 230,827 | 9,892.38 | 7,213.34 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,478,160 | 10,392,431 | 1,047.82 | 1,039.24 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,780,084 | 15,694,355 | 1,578.01 | 1,569.44 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,377,805 | 10,292,076 | 1,037.78 | 1,029.21 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,679,604 | 15,593,875 | 1,567.96 | 1,559.39 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 96,672 | 11,193 | 96,672 | 11,193 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 639,151,311 | 637,429,537 | 63,915.13 | 63,742.95 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,286,635 | 9,200,444 | 290,207.34 | 287,513.88 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 142,424 | 56,022 | 142,424 | 56,022 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,204,858 | 1,118,558 | 1,204,858 | 1,118,558 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 132,136 | 46,407 | 132,136 | 46,407 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 434,541 | 349,056 | 434,541 | 349,056 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 432,841 | 347,226 | 432,841 | 347,226 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 16,150,074 | 16,064,345 | 1,615.01 | 1,606.43 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 23,093,747 | 23,008,018 | 2,309.37 | 2,300.80 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 342,769 | 257,154 | 342,769 | 257,154 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 92,599 | 7,120 | 92,599 | 7,120 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 849,706 | 763,980 | 26,553.31 | 23,874.38 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 120,763 | 34,926 | 120,763 | 34,926 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 115,173 | 29,329 | 115,173 | 29,329 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,101,938 | 13,015,628 | 409,435.56 | 406,738.38 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 719,667 | 633,239 | 719,667 | 633,239 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 889,399 | 803,673 | 27,793.72 | 25,114.78 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 120,868 | 35,031 | 120,868 | 35,031 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 115,886 | 30,042 | 115,886 | 30,042 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,759,551 | 154,673,694 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,759,171 | 153,673,314 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 2,947,502 | 2,861,201 | 92,109.44 | 89,412.53 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 947,626 | 860,845 | 947,626 | 860,845 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,781 | 11,314 | 96,781 | 11,314 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 133,157 | 47,313 | 133,157 | 47,313 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 316,372 | 230,528 | 9,886.62 | 7,204 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,563 | 101,643,706 | 1,017.30 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,612 | 154,673,755 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,729,225 | 100,643,368 | 1,007.29 | 1,006.43 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,145 | 153,673,288 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,790 | 11,323 | 96,790 | 11,323 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,558,492,107 | 6,541,614,645 | 65,584.92 | 65,416.15 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,525,155 | 23,438,845 | 735,161.09 | 732,463.91 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 142,320 | 55,919 | 142,320 | 55,919 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,857,460 | 1,771,032 | 1,857,460 | 1,771,032 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 132,322 | 46,478 | 132,322 | 46,478 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 440,672 | 355,063 | 440,672 | 355,063 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 430,338 | 344,595 | 430,338 | 344,595 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,072,466 | 157,986,609 | 1,580.72 | 1,579.87 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,659,959 | 227,574,102 | 2,276.60 | 2,275.74 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 343,324 | 257,456 | 343,324 | 257,456 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,619 | 7,152 | 92,619 | 7,152 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,141,414 | 7,055,652 | 71,414.14 | 70,556.52 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,669,800 | 2,584,422 | 83,431.25 | 80,763.19 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,038 | 92,148 | 177,038 | 92,148 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,311 | 91,421 | 176,311 | 91,421 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,015 | 96,125 | 60,338.33 | 32,041.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,119 | 101,845 | 187,119 | 101,845 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 412,233 | 326,879 | 15,855.12 | 12,572.27 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,762 | 303,309 | 19,438.10 | 15,165.45 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 336,479 | 250,990 | 22,431.93 | 16,732.67 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,352 | 348,462 | 4,333.52 | 3,484.62 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 358,971 | 274,081 | 3,589.71 | 2,740.81 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 358,744 | 273,366 | 358,744 | 273,366 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 198,569 | 113,679 | 198,569 | 113,679 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 254,360 | 169,470 | 7,948.75 | 5,295.94 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,064 | 92,174 | 177,064 | 92,174 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,232 | 145,342 | 7,194.75 | 4,541.94 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,310 | 91,420 | 176,310 | 91,420 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 356,640 | 271,262 | 356,640 | 271,262 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,499,712 | 1,414,334 | 46,866 | 44,197.94 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 382,730 | 297,352 | 382,730 | 297,352 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,165 | 10,275 | 95,165 | 10,275 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 437,999 | 353,109 | 4,379.99 | 3,531.09 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 272,827 | 187,937 | 8,525.84 | 5,873.03 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,636 | 348,746 | 4,336.36 | 3,487.46 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 431,111 | 346,221 | 4,311.11 | 3,462.21 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 194,848 | 109,958 | 194,848 | 109,958 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,152 | 10,262 | 95,152 | 10,262 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 178,571 | 93,681 | 178,571 | 93,681 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 175,888 | 90,998 | 175,888 | 90,998 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,171 | 156,908 | 244,171 | 156,908 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 280,545 | 195,655 | 8,767.03 | 6,114.22 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 321,274 | 236,384 | 13,386.42 | 9,849.33 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,888,466 | 2,802,865 | 28,884.66 | 28,028.65 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 554,619 | 469,729 | 5,546.19 | 4,697.29 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,453 | 129,563 | 214,453 | 129,563 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 320,214 | 235,324 | 10,006.69 | 7,353.88 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 355,927 | 270,549 | 355,927 | 270,549 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 382,017 | 296,639 | 382,017 | 296,639 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 357,167 | 272,277 | 14,286.68 | 10,891.08 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 360,325 | 275,435 | 14,413 | 11,017.40 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 387,356 | 301,978 | 387,356 | 301,978 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,383 | 107,005 | 192,383 | 107,005 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,343 | 9,453 | 94,343 | 9,453 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 358,731 | 273,353 | 358,731 | 273,353 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 384,077 | 298,699 | 384,077 | 298,699 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 389,450 | 304,072 | 389,450 | 304,072 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,792 | 90,414 | 175,792 | 90,414 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 434,482 | 349,592 | 4,344.82 | 3,495.92 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 430,795 | 345,905 | 4,307.95 | 3,459.05 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 359,337 | 274,447 | 3,593.37 | 2,744.47 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 357,895 | 273,005 | 3,578.95 | 2,730.05 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 957,445,557 | 956,587,937 | 95,744.56 | 95,658.79 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 5,737,179 | 5,651,801 | 179,286.84 | 176,618.78 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 257,986 | 173,096 | 257,986 | 173,096 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,391 | 12,501 | 97,391 | 12,501 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,015 | 96,125 | 60,338.33 | 32,041.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,936 | 101,683 | 186,936 | 101,683 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 413,108 | 327,600 | 15,888.77 | 12,600 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,574 | 303,066 | 19,428.70 | 15,153.30 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 336,044 | 250,915 | 22,402.93 | 16,727.67 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,003,355 | 27,918,465 | 2,800.34 | 2,791.85 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,326,914 | 18,242,024 | 1,832.69 | 1,824.20 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 449,077 | 363,699 | 449,077 | 363,699 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,099 | 203,209 | 288,099 | 203,209 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,165,742 | 1,080,852 | 36,429.44 | 33,776.62 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,012 | 173,122 | 258,012 | 173,122 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 185,673 | 100,783 | 5,802.28 | 3,149.47 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,390 | 12,500 | 97,390 | 12,500 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 446,025 | 360,647 | 446,025 | 360,647 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,579,045 | 1,493,289 | 49,345.16 | 46,665.28 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 555,125 | 469,276 | 555,125 | 469,276 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,285 | 10,395 | 95,285 | 10,395 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,226,902 | 26,142,012 | 2,622.69 | 2,614.20 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,162,237 | 1,077,347 | 36,319.91 | 33,667.09 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,757,239 | 25,672,349 | 2,575.72 | 2,567.23 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,793,214 | 27,708,324 | 2,779.32 | 2,770.83 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 187,446 | 102,556 | 187,446 | 102,556 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,272 | 10,382 | 95,272 | 10,382 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 259,410 | 174,520 | 259,410 | 174,520 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 96,970 | 12,080 | 96,970 | 12,080 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 244,171 | 156,908 | 244,171 | 156,908 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,170,936 | 1,085,916 | 36,591.75 | 33,934.88 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,170,695 | 1,085,675 | 36,584.22 | 33,927.34 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 516,142,744 | 514,433,051 | 51,614.27 | 51,443.31 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,093,290 | 2,008,400 | 8,176.91 | 7,845.31 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,215 | 28,325 | 113,215 | 28,325 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,583 | 1,138,563 | 38,236.97 | 35,580.09 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 445,312 | 359,934 | 445,312 | 359,934 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 554,412 | 468,563 | 554,412 | 468,563 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,216,144 | 1,131,254 | 38,004.50 | 35,351.69 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,216,855 | 1,131,835 | 38,026.72 | 35,369.84 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 577,169 | 491,791 | 577,169 | 491,791 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 105,991 | 20,613 | 105,991 | 20,613 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,343 | 9,453 | 94,343 | 9,453 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 449,064 | 363,686 | 449,064 | 363,686 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 557,552 | 471,703 | 557,552 | 471,703 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 580,211 | 494,833 | 580,211 | 494,833 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 96,872 | 11,494 | 96,872 | 11,494 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,916,485 | 25,831,595 | 2,591.65 | 2,583.16 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,792,898 | 27,708,008 | 2,779.29 | 2,770.80 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,327,280 | 18,242,390 | 1,832.73 | 1,824.24 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,266,438 | 18,181,548 | 1,826.64 | 1,818.15 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 15,807,103,803 | 15,798,699,127 | 158,071.04 | 157,986.99 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,049,500 | 9,964,122 | 314,046.88 | 311,378.81 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,594 | 253,704 | 338,594 | 253,704 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 257,867 | 172,977 | 257,867 | 172,977 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,015 | 96,125 | 60,338.33 | 32,041.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,936 | 101,683 | 186,936 | 101,683 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 413,108 | 327,600 | 15,888.77 | 12,600 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 388,574 | 303,066 | 19,428.70 | 15,153.30 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 336,044 | 250,915 | 22,402.93 | 16,727.67 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 278,906,758 | 278,821,868 | 2,789.07 | 2,788.22 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,107,070 | 182,022,180 | 1,821.07 | 1,820.22 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 546,267 | 460,889 | 546,267 | 460,889 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,164 | 300,274 | 385,164 | 300,274 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,065,033 | 3,980,143 | 127,032.28 | 124,379.47 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 338,620 | 253,730 | 338,620 | 253,730 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 360,905 | 276,015 | 11,278.28 | 8,625.47 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 257,866 | 172,976 | 257,866 | 172,976 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 542,607 | 457,229 | 542,607 | 457,229 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,753,374 | 3,667,996 | 117,292.94 | 114,624.88 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 749,071 | 663,693 | 749,071 | 663,693 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,285 | 10,395 | 95,285 | 10,395 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,606,499 | 283,521,609 | 2,836.06 | 2,835.22 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,466,400 | 2,381,510 | 77,075 | 74,422.19 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 278,906,836 | 278,821,946 | 2,789.07 | 2,788.22 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,806,617 | 276,721,727 | 2,768.07 | 2,767.22 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 374,391 | 289,501 | 374,391 | 289,501 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,272 | 10,382 | 95,272 | 10,382 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,020 | 255,130 | 340,020 | 255,130 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,448 | 172,558 | 257,448 | 172,558 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,171 | 156,908 | 244,171 | 156,908 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,467,938 | 2,382,918 | 77,123.06 | 74,466.19 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,913,772 | 2,828,752 | 91,055.38 | 88,398.50 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 10,192,244,662 | 10,175,483,504 | 101,922.45 | 101,754.84 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,002,701 | 9,917,811 | 39,073.05 | 38,741.45 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,332 | 18,442 | 103,332 | 18,442 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,139 | 2,568,119 | 82,910.59 | 80,253.72 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 541,894 | 456,516 | 541,894 | 456,516 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 748,358 | 662,980 | 748,358 | 662,980 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,915,778 | 2,830,888 | 91,118.06 | 88,465.25 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,916,743 | 2,831,723 | 91,148.22 | 88,491.34 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 777,827 | 692,449 | 777,827 | 692,449 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,062 | 207,684 | 293,062 | 207,684 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,343 | 9,453 | 94,343 | 9,453 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 546,254 | 460,876 | 546,254 | 460,876 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 751,974 | 666,596 | 751,974 | 666,596 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 781,477 | 696,099 | 781,477 | 696,099 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,348 | 171,970 | 257,348 | 171,970 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,506,082 | 280,421,192 | 2,805.06 | 2,804.21 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,806,301 | 276,721,411 | 2,768.06 | 2,767.21 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,107,230 | 182,022,340 | 1,821.07 | 1,820.22 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,506,594 | 181,421,704 | 1,815.07 | 1,814.22 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,223,186 | 8,137,074 | 82,231.86 | 81,370.74 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,022,922 | 2,937,194 | 94,466.31 | 91,787.31 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,733 | 18,493 | 103,733 | 18,493 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,846 | 17,606 | 102,846 | 17,606 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,951 | 97,839 | 60,983.67 | 32,613 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,915 | 106,419 | 191,915 | 106,419 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 509,456 | 423,559 | 19,594.46 | 16,290.73 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 483,004 | 397,434 | 24,150.20 | 19,871.70 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 428,884 | 343,127 | 28,592.27 | 22,875.13 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 455,891 | 370,651 | 4,558.91 | 3,706.51 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 381,510 | 296,270 | 3,815.10 | 2,962.70 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 370,099 | 284,371 | 370,099 | 284,371 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 125,268 | 40,028 | 125,268 | 40,028 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 402,385 | 317,145 | 12,574.53 | 9,910.78 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 103,763 | 18,523 | 103,763 | 18,523 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,247 | 220,007 | 9,538.97 | 6,875.22 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,849 | 17,609 | 102,849 | 17,609 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 363,437 | 277,709 | 363,437 | 277,709 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,552,461 | 1,466,733 | 48,514.41 | 45,835.41 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 387,727 | 301,999 | 387,727 | 301,999 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,184 | 10,958 | 96,184 | 10,958 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 460,538 | 375,298 | 4,605.38 | 3,752.98 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 284,486 | 199,246 | 8,890.19 | 6,226.44 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 456,175 | 370,935 | 4,561.75 | 3,709.35 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,650 | 368,410 | 4,536.50 | 3,684.10 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 121,547 | 36,307 | 121,547 | 36,307 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,171 | 10,945 | 96,171 | 10,945 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 105,270 | 20,030 | 105,270 | 20,030 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,427 | 17,187 | 102,427 | 17,187 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 405,483 | 317,884 | 405,483 | 317,884 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 292,215 | 206,964 | 9,131.72 | 6,467.62 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 331,358 | 246,107 | 13,806.58 | 10,254.46 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 2,938,394 | 2,852,335 | 29,383.94 | 28,523.35 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 599,014 | 513,774 | 5,990.14 | 5,137.74 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,521 | 55,281 | 140,521 | 55,281 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 331,444 | 246,193 | 10,357.62 | 7,693.53 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 362,724 | 276,996 | 362,724 | 276,996 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 387,014 | 301,286 | 387,014 | 301,286 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 367,578 | 282,338 | 14,703.12 | 11,293.52 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 370,550 | 285,299 | 14,822 | 11,411.96 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 398,065 | 312,337 | 398,065 | 312,337 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 119,111 | 33,383 | 119,111 | 33,383 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,362 | 10,136 | 95,362 | 10,136 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 370,086 | 284,358 | 370,086 | 284,358 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 391,282 | 305,554 | 391,282 | 305,554 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 404,717 | 318,989 | 404,717 | 318,989 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,520 | 16,792 | 102,520 | 16,792 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 457,021 | 371,781 | 4,570.21 | 3,717.81 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,334 | 368,094 | 4,533.34 | 3,680.94 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 381,876 | 296,636 | 3,818.76 | 2,966.36 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 380,434 | 295,194 | 3,804.34 | 2,951.94 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,105,733,587 | 1,104,872,467 | 110,573.36 | 110,487.25 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 6,523,716 | 6,437,988 | 203,866.12 | 201,187.12 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,474 | 21,251 | 106,474 | 21,251 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,555 | 16,298 | 101,555 | 16,298 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,157 | 97,959 | 61,052.33 | 32,653 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,728 | 186,253 | 271,728 | 186,253 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 514,588 | 428,886 | 19,791.85 | 16,495.62 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 485,154 | 399,673 | 24,257.70 | 19,983.65 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 430,379 | 344,779 | 28,691.93 | 22,985.27 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,860,372 | 29,775,132 | 2,986.04 | 2,977.51 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,183,931 | 20,098,691 | 2,018.39 | 2,009.87 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 544,151 | 458,423 | 544,151 | 458,423 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 137,562 | 52,322 | 137,562 | 52,322 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 699,051 | 613,929 | 21,845.34 | 19,185.28 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 107,552 | 22,312 | 107,552 | 22,312 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 319,726 | 234,614 | 9,991.44 | 7,331.69 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,554 | 16,297 | 101,554 | 16,297 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 375,632 | 289,904 | 375,632 | 289,904 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,753,907 | 1,667,855 | 54,809.59 | 52,120.47 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 716,229 | 630,013 | 716,229 | 630,013 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,304 | 11,078 | 96,304 | 11,078 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 28,083,919 | 27,998,679 | 2,808.39 | 2,799.87 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 536,660 | 451,420 | 16,770.62 | 14,106.88 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,614,256 | 27,529,016 | 2,761.43 | 2,752.90 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,650,231 | 29,564,991 | 2,965.02 | 2,956.50 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 111,739 | 26,482 | 111,739 | 26,482 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,291 | 11,065 | 96,291 | 11,065 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 107,898 | 22,662 | 107,898 | 22,662 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,130 | 15,873 | 101,130 | 15,873 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 405,487 | 317,888 | 405,487 | 317,888 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 544,847 | 459,596 | 17,026.47 | 14,362.38 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,817 | 540,566 | 19,556.78 | 16,892.69 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 557,519,640 | 555,805,084 | 55,751.96 | 55,580.51 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,143,371 | 2,058,131 | 8,372.54 | 8,039.57 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,044 | 31,787 | 117,044 | 31,787 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 518,610 | 433,359 | 16,206.56 | 13,542.47 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 374,919 | 289,191 | 374,919 | 289,191 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 715,516 | 629,300 | 715,516 | 629,300 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 670,371 | 585,131 | 20,949.09 | 18,285.34 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 672,542 | 587,291 | 21,016.94 | 18,352.84 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 751,009 | 665,281 | 751,009 | 665,281 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 110,313 | 24,568 | 110,313 | 24,568 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,362 | 10,136 | 95,362 | 10,136 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 544,138 | 458,410 | 544,138 | 458,410 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 720,270 | 634,054 | 720,270 | 634,054 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 759,518 | 673,790 | 759,518 | 673,790 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,225 | 15,480 | 101,225 | 15,480 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,773,502 | 27,688,262 | 2,777.35 | 2,768.83 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,649,915 | 29,564,675 | 2,964.99 | 2,956.47 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,184,297 | 20,099,057 | 2,018.43 | 2,009.91 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,123,455 | 20,038,215 | 2,012.35 | 2,003.82 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,721,435,813 | 17,712,996,837 | 177,214.36 | 177,129.97 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 10,923,572 | 10,837,844 | 341,361.62 | 338,682.62 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 107,968 | 22,745 | 107,968 | 22,745 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,081 | 21,858 | 107,081 | 21,858 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,157 | 97,959 | 61,052.33 | 32,653 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,728 | 186,253 | 271,728 | 186,253 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 594,570 | 508,868 | 22,868.08 | 19,571.85 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 565,136 | 479,655 | 28,256.80 | 23,982.75 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 510,370 | 424,770 | 34,024.67 | 28,318 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 296,633,165 | 296,547,925 | 2,966.33 | 2,965.48 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 199,833,477 | 199,748,237 | 1,998.33 | 1,997.48 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 562,612 | 476,884 | 562,612 | 476,884 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 154,303 | 69,063 | 154,303 | 69,063 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 614,578 | 529,456 | 19,205.56 | 16,545.50 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 107,759 | 22,519 | 107,759 | 22,519 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 659,688 | 574,566 | 20,615.25 | 17,955.19 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,845 | 21,605 | 106,845 | 21,605 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 391,844 | 306,116 | 391,844 | 306,116 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,908,115 | 3,822,505 | 122,128.59 | 119,453.28 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 838,625 | 752,897 | 838,625 | 752,897 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,304 | 11,078 | 96,304 | 11,078 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 301,332,906 | 301,247,666 | 3,013.33 | 3,012.48 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 320,499 | 235,259 | 10,015.59 | 7,351.84 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 296,633,243 | 296,548,003 | 2,966.33 | 2,965.48 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 294,533,024 | 294,447,784 | 2,945.33 | 2,944.48 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 143,530 | 58,290 | 143,530 | 58,290 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,291 | 11,065 | 96,291 | 11,065 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 109,394 | 24,158 | 109,394 | 24,158 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,662 | 21,426 | 106,662 | 21,426 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 405,487 | 317,888 | 405,487 | 317,888 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 322,037 | 236,667 | 10,063.66 | 7,395.84 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 532,228 | 446,858 | 16,632.12 | 13,964.31 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 11,055,381,887 | 11,038,577,409 | 110,553.82 | 110,385.77 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,532,402 | 2,447,162 | 9,892.20 | 9,559.23 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,551 | 19,325 | 104,551 | 19,325 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,004 | 341,634 | 13,343.88 | 10,676.06 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 391,131 | 305,403 | 391,131 | 305,403 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 837,912 | 752,184 | 837,912 | 752,184 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 607,054 | 521,814 | 18,970.44 | 16,306.69 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 615,240 | 529,870 | 19,226.25 | 16,558.44 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 792,769 | 707,041 | 792,769 | 707,041 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 142,230 | 56,502 | 142,230 | 56,502 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,362 | 10,136 | 95,362 | 10,136 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 562,599 | 476,871 | 562,599 | 476,871 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 848,294 | 762,566 | 848,294 | 762,566 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 803,527 | 717,799 | 803,527 | 717,799 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,516 | 20,788 | 106,516 | 20,788 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 298,232,489 | 298,147,249 | 2,982.32 | 2,981.47 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 294,532,708 | 294,447,468 | 2,945.33 | 2,944.47 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 199,833,637 | 199,748,397 | 1,998.34 | 1,997.48 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 199,233,001 | 199,147,761 | 1,992.33 | 1,991.48 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,555,369 | 1,469,510 | 48,605.28 | 45,922.19 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 311,522 | 225,632 | 311,522 | 225,632 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 198,778 | 112,888 | 198,778 | 112,888 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,140 | 10,250 | 95,140 | 10,250 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,146 | 10,256 | 95,146 | 10,256 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,023,501 | 2,937,871 | 30,235.01 | 29,378.71 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,100,588 | 1,014,729 | 34,393.38 | 31,710.28 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 196,687 | 110,797 | 196,687 | 110,797 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 196,687 | 110,797 | 196,687 | 110,797 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,291 | 13,401 | 99,291 | 13,401 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,045 | 13,155 | 99,045 | 13,155 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 196,922 | 111,032 | 196,922 | 111,032 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 107,035 | 21,761 | 107,035 | 21,761 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 101,499 | 16,225 | 101,499 | 16,225 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 273,412 | 188,138 | 2,734.12 | 1,881.38 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 216,109 | 130,835 | 2,161.09 | 1,308.35 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 211,034 | 125,760 | 2,110.34 | 1,257.60 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 637,091 | 551,817 | 6,370.91 | 5,518.17 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 195,282 | 110,008 | 1,952.82 | 1,100.08 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 111,291 | 26,017 | 111,291 | 26,017 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 99,974 | 14,700 | 99,974 | 14,700 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 140,671 | 55,542 | 140,671 | 55,542 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,230,013 | 3,144,268 | 100,937.91 | 98,258.38 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,023,851 | 937,961 | 1,023,851 | 937,961 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,020,943 | 935,053 | 1,020,943 | 935,053 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 95,260 | 10,370 | 95,260 | 10,370 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 95,266 | 10,376 | 95,266 | 10,376 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 550,966,741 | 549,251,623 | 55,096.67 | 54,925.16 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 5,127,588 | 5,041,843 | 160,237.12 | 157,557.59 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 933,062 | 847,172 | 933,062 | 847,172 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 933,062 | 847,172 | 933,062 | 847,172 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,300 | 93,410 | 179,300 | 93,410 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,054 | 93,164 | 179,054 | 93,164 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 932,942 | 847,052 | 932,942 | 847,052 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 794,427 | 709,153 | 794,427 | 709,153 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 181,495 | 96,221 | 181,495 | 96,221 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 21,815,590 | 21,730,316 | 2,181.56 | 2,173.03 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 13,938,396 | 13,853,122 | 1,393.84 | 1,385.31 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 14,289,187 | 14,203,913 | 1,428.92 | 1,420.39 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 56,100,554 | 56,015,280 | 5,610.06 | 5,601.53 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 12,174,351 | 12,089,077 | 1,217.44 | 1,208.91 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 877,256 | 791,982 | 877,256 | 791,982 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 179,970 | 94,696 | 179,970 | 94,696 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 895,366 | 809,973 | 895,366 | 809,973 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,682,897 | 3,597,152 | 115,090.53 | 112,411 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,568,427 | 1,482,537 | 1,568,427 | 1,482,537 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,051 | 1,105,161 | 1,191,051 | 1,105,161 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,260 | 10,370 | 95,260 | 10,370 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,266 | 10,376 | 95,266 | 10,376 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,962,515,891 | 8,945,706,495 | 89,625.16 | 89,457.06 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,432,638 | 22,346,893 | 701,019.94 | 698,340.41 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,710,271 | 2,624,381 | 2,710,271 | 2,624,381 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,710,271 | 2,624,381 | 2,710,271 | 2,624,381 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 179,469 | 93,579 | 179,469 | 93,579 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 179,444 | 93,554 | 179,444 | 93,554 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,708,967 | 2,623,077 | 2,708,967 | 2,623,077 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 788,216 | 702,942 | 788,216 | 702,942 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 181,605 | 96,331 | 181,605 | 96,331 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 215,410,545 | 215,325,271 | 2,154.11 | 2,153.25 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 137,270,604 | 137,185,330 | 1,372.71 | 1,371.85 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 140,785,390 | 140,700,116 | 1,407.85 | 1,407.00 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 559,156,212 | 559,070,938 | 5,591.56 | 5,590.71 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 119,691,970 | 119,606,696 | 1,196.92 | 1,196.07 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,148,557 | 2,063,283 | 2,148,557 | 2,063,283 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 180,111 | 94,837 | 180,111 | 94,837 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 980,446 | 895,317 | 980,446 | 895,317 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,572,940 | 1,486,745 | 49,154.38 | 46,460.78 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 473,416 | 387,203 | 473,416 | 387,203 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 362,909 | 276,696 | 362,909 | 276,696 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 95,965 | 10,853 | 95,965 | 10,853 |
| rtree | stable | 100 | len | 1 / call | 1 | 95,971 | 10,859 | 95,971 | 10,859 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,234,175 | 3,148,204 | 32,341.75 | 31,482.04 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,302,464 | 1,216,269 | 40,702 | 38,008.41 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 360,938 | 274,691 | 360,938 | 274,691 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 360,938 | 274,691 | 360,938 | 274,691 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 102,672 | 16,459 | 102,672 | 16,459 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 102,227 | 15,980 | 102,227 | 15,980 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 361,464 | 275,251 | 361,464 | 275,251 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 191,238 | 105,607 | 191,238 | 105,607 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 104,741 | 19,110 | 104,741 | 19,110 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 370,740 | 285,109 | 3,707.40 | 2,851.09 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 310,599 | 224,968 | 3,105.99 | 2,249.68 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 306,232 | 220,601 | 3,062.32 | 2,206.01 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 775,293 | 689,662 | 7,752.93 | 6,896.62 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 291,907 | 206,276 | 2,919.07 | 2,062.76 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 195,928 | 110,297 | 195,928 | 110,297 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 103,216 | 17,585 | 103,216 | 17,585 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 228,609 | 143,123 | 228,609 | 143,123 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,453,848 | 3,367,757 | 107,932.75 | 105,242.41 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,029,380 | 943,268 | 1,029,380 | 943,268 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,026,080 | 939,968 | 1,026,080 | 939,968 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 96,199 | 10,973 | 96,199 | 10,973 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 96,205 | 10,979 | 96,205 | 10,979 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 569,820,736 | 568,098,110 | 56,982.07 | 56,809.81 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,279,813 | 5,193,722 | 164,994.16 | 162,303.81 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 858,994 | 772,737 | 858,994 | 772,737 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 858,994 | 772,737 | 858,994 | 772,737 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 102,460 | 16,348 | 102,460 | 16,348 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 102,256 | 15,999 | 102,256 | 15,999 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 859,198 | 773,086 | 859,198 | 773,086 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 488,101 | 402,460 | 488,101 | 402,460 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 104,753 | 19,112 | 104,753 | 19,112 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 23,708,120 | 23,622,479 | 2,370.81 | 2,362.25 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 16,220,459 | 16,134,818 | 1,622.05 | 1,613.48 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 16,296,145 | 16,210,504 | 1,629.61 | 1,621.05 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 62,114,340 | 62,028,699 | 6,211.43 | 6,202.87 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 14,162,726 | 14,077,085 | 1,416.27 | 1,407.71 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 651,762 | 566,121 | 651,762 | 566,121 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 103,228 | 17,587 | 103,228 | 17,587 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 514,082 | 428,607 | 514,082 | 428,607 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,898,505 | 3,812,414 | 121,828.28 | 119,137.94 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,730,748 | 1,644,636 | 1,730,748 | 1,644,636 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,196,113 | 1,110,001 | 1,196,113 | 1,110,001 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,199 | 10,973 | 96,199 | 10,973 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,205 | 10,979 | 96,205 | 10,979 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,235,447,350 | 9,218,556,596 | 92,354.47 | 92,185.57 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,875,196 | 19,789,105 | 621,099.88 | 618,409.53 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,248,222 | 2,161,965 | 2,248,222 | 2,161,965 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,248,222 | 2,161,965 | 2,248,222 | 2,161,965 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 102,635 | 16,523 | 102,635 | 16,523 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 102,652 | 16,395 | 102,652 | 16,395 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,249,587 | 2,163,475 | 2,249,587 | 2,163,475 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 480,884 | 395,243 | 480,884 | 395,243 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 104,869 | 19,228 | 104,869 | 19,228 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 234,354,925 | 234,269,284 | 2,343.55 | 2,342.69 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 159,898,095 | 159,812,454 | 1,598.98 | 1,598.12 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 160,583,972 | 160,498,331 | 1,605.84 | 1,604.98 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 619,328,388 | 619,242,747 | 6,193.28 | 6,192.43 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 139,458,429 | 139,372,788 | 1,394.58 | 1,393.73 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,537,117 | 1,451,476 | 1,537,117 | 1,451,476 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 103,375 | 17,734 | 103,375 | 17,734 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 597,008 | 511,533 | 597,008 | 511,533 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 109,772 | 24,498 | 109,772 | 24,498 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 162,146 | 76,872 | 1,621.46 | 768.72 |
| set | retained | 100 | any-first | 1 / keys | 1 | 109,754 | 24,480 | 109,754 | 24,480 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 162,126 | 76,852 | 1,621.26 | 768.52 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,086,955 | 1,001,193 | 10,869.55 | 10,011.93 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 569,249 | 483,487 | 17,789.03 | 15,108.97 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,471 | 6,093 | 91,471 | 6,093 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 294,345 | 209,102 | 9,198.28 | 6,534.44 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 382,581 | 297,338 | 11,955.66 | 9,291.81 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,979,674 | 4,892,040 | 49,796.74 | 48,920.40 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,812,908 | 4,727,157 | 48,129.08 | 47,271.57 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,624,002 | 2,536,254 | 26,240.02 | 25,362.54 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,995,933 | 2,910,171 | 29,959.33 | 29,101.71 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,376,983 | 1,291,366 | 43,030.72 | 40,355.19 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,828,711 | 1,743,094 | 57,147.22 | 54,471.69 |
| set | retained | 100 | find-first | 1 / keys | 1 | 109,720 | 24,446 | 109,720 | 24,446 |
| set | retained | 100 | find-last | 100 / keys | 1 | 161,807 | 76,533 | 1,618.07 | 765.33 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 161,895 | 76,621 | 1,618.95 | 766.21 |
| set | retained | 100 | first | 1 / call | 1 | 110,121 | 24,847 | 110,121 | 24,847 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 161,130 | 75,856 | 1,611.30 | 758.56 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 161,821 | 76,547 | 1,618.21 | 765.47 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,795,992 | 4,708,331 | 47,959.92 | 47,083.31 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 294,154 | 208,911 | 9,192.31 | 6,528.47 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 381,974 | 296,731 | 11,936.69 | 9,272.84 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,359,023 | 1,273,292 | 42,469.47 | 39,790.38 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,811,028 | 1,725,297 | 56,594.62 | 53,915.53 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 212,573 | 126,811 | 212,573 | 126,811 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,635,257 | 2,547,509 | 26,352.57 | 25,475.09 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,943,873 | 2,858,111 | 29,438.73 | 28,581.11 |
| set | retained | 100 | is-empty | 1 / call | 1 | 95,136 | 10,246 | 95,136 | 10,246 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 120,534 | 35,260 | 4,821.36 | 1,410.40 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 163,007 | 77,733 | 1,630.07 | 777.33 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 123,662 | 38,388 | 3,864.44 | 1,199.62 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 131,161 | 45,887 | 4,098.78 | 1,433.97 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 169,812 | 84,538 | 1,698.12 | 845.38 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 126,256 | 40,982 | 3,945.50 | 1,280.69 |
| set | retained | 100 | last | 1 / call | 1 | 113,903 | 28,629 | 113,903 | 28,629 |
| set | retained | 100 | len | 1 / call | 1 | 95,145 | 10,255 | 95,145 | 10,255 |
| set | retained | 100 | new-empty | 1 / call | 1 | 254,562 | 167,299 | 254,562 | 167,299 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,326,972 | 2,241,210 | 72,717.88 | 70,037.81 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,323,291 | 2,237,529 | 72,602.84 | 69,922.78 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,541,643 | 4,456,058 | 45,416.43 | 44,560.58 |
| set | retained | 100 | range-empty | 1 / call | 1 | 109,769 | 24,495 | 109,769 | 24,495 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 135,548 | 50,274 | 4,235.88 | 1,571.06 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 141,425 | 56,151 | 4,419.53 | 1,754.72 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 135,112 | 49,838 | 4,222.25 | 1,557.44 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 141,639 | 56,365 | 4,426.22 | 1,761.41 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 90,942 | 6,052 | 90,942 | 6,052 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 708,346 | 622,615 | 22,135.81 | 19,456.72 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,319,072 | 2,233,341 | 72,471 | 69,791.91 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,489,452 | 3,403,690 | 34,894.52 | 34,036.90 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 707,822 | 622,091 | 22,119.44 | 19,440.34 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,327,676 | 2,241,945 | 72,739.88 | 70,060.78 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,376,821 | 1,291,204 | 43,025.66 | 40,350.12 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,828,549 | 1,742,932 | 57,142.16 | 54,466.62 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 239,083 | 153,809 | 2,390.83 | 1,538.09 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 122,859 | 37,585 | 3,839.34 | 1,174.53 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 125,319 | 40,045 | 3,916.22 | 1,251.41 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,433,293 | 7,345,545 | 74,332.93 | 73,455.45 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,283,437 | 9,111,913 | 46,417.18 | 45,559.57 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 190,793 | 105,519 | 190,793 | 105,519 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,691,986 | 6,606,712 | 669.20 | 660.67 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 190,775 | 105,501 | 190,775 | 105,501 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,691,966 | 6,606,692 | 669.20 | 660.67 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 126,286,363 | 125,428,754 | 12,628.64 | 12,542.88 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,103,267 | 1,017,505 | 34,477.09 | 31,797.03 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 91,591 | 6,213 | 91,591 | 6,213 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 492,224 | 407,095 | 15,382 | 12,721.72 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 769,618 | 684,489 | 24,050.56 | 21,390.28 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 503,829,991 | 503,742,330 | 50,383.00 | 50,374.23 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 509,269,724 | 508,412,115 | 50,926.97 | 50,841.21 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 257,192,409 | 257,104,661 | 25,719.24 | 25,710.47 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 324,810,610 | 323,952,990 | 32,481.06 | 32,395.30 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,692,860 | 1,607,098 | 52,901.88 | 50,221.81 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,277,828 | 2,192,066 | 71,182.12 | 68,502.06 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 190,741 | 105,467 | 190,741 | 105,467 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,671,847 | 6,586,573 | 667.18 | 658.66 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,671,935 | 6,586,661 | 667.19 | 658.67 |
| set | retained | 10,000 | first | 1 / call | 1 | 191,142 | 105,868 | 191,142 | 105,868 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,661,150 | 6,575,876 | 666.12 | 657.59 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,721,241 | 6,635,967 | 672.12 | 663.60 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 495,255,746 | 495,168,085 | 49,525.57 | 49,516.81 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 492,417 | 407,288 | 15,388.03 | 12,727.75 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 769,395 | 684,266 | 24,043.59 | 21,383.31 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,696,437 | 1,610,820 | 53,013.66 | 50,338.12 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,266,565 | 2,180,948 | 70,830.16 | 68,154.62 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 545,914 | 460,152 | 545,914 | 460,152 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 257,107,797 | 257,020,049 | 25,710.78 | 25,702.00 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 327,398,495 | 326,540,875 | 32,739.85 | 32,654.09 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 95,256 | 10,366 | 95,256 | 10,366 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 456,068 | 370,794 | 14,252.12 | 11,587.31 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,781,827 | 6,696,553 | 678.18 | 669.66 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 284,982 | 199,708 | 8,905.69 | 6,240.88 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 487,035 | 401,761 | 15,219.84 | 12,555.03 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,101,845 | 7,016,571 | 710.18 | 701.66 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 478,113 | 392,839 | 14,941.03 | 12,276.22 |
| set | retained | 10,000 | last | 1 / call | 1 | 382,528 | 297,254 | 382,528 | 297,254 |
| set | retained | 10,000 | len | 1 / call | 1 | 95,265 | 10,375 | 95,265 | 10,375 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 254,562 | 167,299 | 254,562 | 167,299 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,572,816 | 2,487,054 | 80,400.50 | 77,720.44 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,663,921 | 2,578,159 | 83,247.53 | 80,567.47 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 494,587,468 | 492,873,250 | 49,458.75 | 49,287.32 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 355,689 | 270,415 | 355,689 | 270,415 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 455,783 | 370,509 | 14,243.22 | 11,578.41 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 482,489 | 397,215 | 15,077.78 | 12,412.97 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 455,393 | 370,119 | 14,231.03 | 11,566.22 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 482,049 | 396,775 | 15,064.03 | 12,399.22 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 90,942 | 6,052 | 90,942 | 6,052 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,242,615 | 1,156,998 | 38,831.72 | 36,156.19 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,573,052 | 2,487,435 | 80,407.88 | 77,732.34 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 449,335,472 | 448,477,863 | 44,933.55 | 44,847.79 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,242,187 | 1,156,570 | 38,818.34 | 36,142.81 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,581,656 | 2,496,039 | 80,676.75 | 78,001.22 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,732,913 | 1,647,151 | 54,153.53 | 51,473.47 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,287,773 | 2,202,011 | 71,492.91 | 68,812.84 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,411,603 | 14,326,329 | 1,441.16 | 1,432.63 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 284,179 | 198,905 | 8,880.59 | 6,215.78 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 476,954 | 391,680 | 14,904.81 | 12,240 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 762,892,599 | 762,804,851 | 76,289.26 | 76,280.49 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 952,729,512 | 951,014,272 | 47,636.48 | 47,550.71 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 193,990 | 108,716 | 193,990 | 108,716 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,575,570 | 65,490,296 | 655.76 | 654.90 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 193,972 | 108,698 | 193,972 | 108,698 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,575,550 | 65,490,276 | 655.76 | 654.90 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,052,131,254 | 2,043,726,589 | 20,521.31 | 20,437.27 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,198,252 | 1,112,490 | 37,445.38 | 34,765.31 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 91,591 | 6,213 | 91,591 | 6,213 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 537,166 | 452,037 | 16,786.44 | 14,126.16 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 763,186 | 678,057 | 23,849.56 | 21,189.28 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,158,584,826 | 5,158,497,182 | 51,585.85 | 51,584.97 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,360,075,451 | 5,351,670,786 | 53,600.75 | 53,516.71 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,607,727,292 | 2,607,639,544 | 26,077.27 | 26,076.40 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,520,943,760 | 3,512,539,084 | 35,209.44 | 35,125.39 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,089,755 | 2,003,993 | 65,304.84 | 62,624.78 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,441,003 | 2,355,241 | 76,281.34 | 73,601.28 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 193,938 | 108,664 | 193,938 | 108,664 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,375,431 | 65,290,157 | 653.75 | 652.90 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,375,519 | 65,290,245 | 653.76 | 652.90 |
| set | retained | 100,000 | first | 1 / call | 1 | 194,339 | 109,065 | 194,339 | 109,065 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,274,734 | 65,189,460 | 652.75 | 651.89 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,874,825 | 65,789,551 | 658.75 | 657.90 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,997,218,485 | 4,997,130,824 | 49,972.18 | 49,971.31 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 537,359 | 452,230 | 16,792.47 | 14,132.19 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 762,963 | 677,834 | 23,842.59 | 21,182.31 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,094,922 | 2,009,305 | 65,466.31 | 62,790.78 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,432,561 | 2,346,944 | 76,017.53 | 73,342 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 544,876 | 459,114 | 544,876 | 459,114 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,607,326,967 | 2,607,239,219 | 26,073.27 | 26,072.39 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,559,528,641 | 3,551,123,965 | 35,595.29 | 35,511.24 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 95,256 | 10,366 | 95,256 | 10,366 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 532,580 | 447,306 | 16,643.12 | 13,978.31 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,475,411 | 66,390,137 | 664.75 | 663.90 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 368,598 | 283,324 | 11,518.69 | 8,853.88 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 498,564 | 413,290 | 15,580.12 | 12,915.31 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,652,675 | 69,567,401 | 696.53 | 695.67 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 501,478 | 416,204 | 15,671.19 | 13,006.38 |
| set | retained | 100,000 | last | 1 / call | 1 | 402,489 | 317,215 | 402,489 | 317,215 |
| set | retained | 100,000 | len | 1 / call | 1 | 95,265 | 10,375 | 95,265 | 10,375 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 254,562 | 167,299 | 254,562 | 167,299 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,783,663 | 2,697,901 | 86,989.47 | 84,309.41 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,288,159 | 3,202,397 | 102,754.97 | 100,074.91 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,058,605,273 | 6,041,804,697 | 60,586.05 | 60,418.05 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 355,357 | 270,083 | 355,357 | 270,083 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 539,575 | 454,301 | 16,861.72 | 14,196.91 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 587,640 | 502,366 | 18,363.75 | 15,698.94 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 539,111 | 453,837 | 16,847.22 | 14,182.41 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 587,259 | 501,985 | 18,351.84 | 15,687.03 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 90,942 | 6,052 | 90,942 | 6,052 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,221,911 | 1,136,294 | 38,184.72 | 35,509.19 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,788,422 | 2,702,805 | 87,138.19 | 84,462.66 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,113,803,089 | 5,105,398,424 | 51,138.03 | 51,053.98 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,221,483 | 1,135,866 | 38,171.34 | 35,495.81 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,797,010 | 2,711,393 | 87,406.56 | 84,731.03 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,133,200 | 2,047,438 | 66,662.50 | 63,982.44 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,456,564 | 2,370,802 | 76,767.62 | 74,087.56 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,775,187 | 142,689,913 | 1,427.75 | 1,426.90 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 367,795 | 282,521 | 11,493.59 | 8,828.78 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 500,319 | 415,045 | 15,634.97 | 12,970.16 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,709,748,605 | 7,709,660,857 | 77,097.49 | 77,096.61 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,816,235,113 | 9,799,425,761 | 49,081.18 | 48,997.13 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 199,450 | 113,837 | 199,450 | 113,837 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 254,960 | 169,347 | 2,549.60 | 1,693.47 |
| set | stable | 100 | any-first | 1 / keys | 1 | 199,432 | 113,819 | 199,432 | 113,819 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 254,940 | 169,327 | 2,549.40 | 1,693.27 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 1,337,557 | 1,251,456 | 13,375.57 | 12,514.56 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 781,519 | 695,418 | 24,422.47 | 21,731.81 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 92,518 | 6,918 | 92,518 | 6,918 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 603,776 | 518,183 | 18,868 | 16,193.22 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 692,012 | 606,419 | 21,625.38 | 18,950.59 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,456,800 | 5,368,805 | 54,568 | 53,688.05 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,299,803 | 5,213,702 | 52,998.03 | 52,137.02 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,939,106 | 2,850,997 | 29,391.06 | 28,509.97 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,013,512 | 3,927,411 | 40,135.12 | 39,274.11 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,762,765 | 1,676,798 | 55,086.41 | 52,399.94 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,052,959 | 1,966,992 | 64,154.97 | 61,468.50 |
| set | stable | 100 | find-first | 1 / keys | 1 | 199,398 | 113,785 | 199,398 | 113,785 |
| set | stable | 100 | find-last | 100 / keys | 1 | 254,621 | 169,008 | 2,546.21 | 1,690.08 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 254,709 | 169,096 | 2,547.09 | 1,690.96 |
| set | stable | 100 | first | 1 / call | 1 | 199,799 | 114,186 | 199,799 | 114,186 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 253,944 | 168,331 | 2,539.44 | 1,683.31 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 254,635 | 169,022 | 2,546.35 | 1,690.22 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,261,782 | 5,173,782 | 52,617.82 | 51,737.82 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 603,585 | 517,992 | 18,862.03 | 16,187.25 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 691,405 | 605,812 | 21,606.41 | 18,931.62 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,744,805 | 1,658,724 | 54,525.16 | 51,835.12 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,035,276 | 1,949,195 | 63,602.38 | 60,912.34 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 382,322 | 296,221 | 382,322 | 296,221 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,950,361 | 2,862,252 | 29,503.61 | 28,622.52 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,961,452 | 3,875,351 | 39,614.52 | 38,753.51 |
| set | stable | 100 | is-empty | 1 / call | 1 | 95,994 | 10,882 | 95,994 | 10,882 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 210,996 | 125,383 | 8,439.84 | 5,015.32 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 255,821 | 170,208 | 2,558.21 | 1,702.08 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 214,124 | 128,511 | 6,691.38 | 4,015.97 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 221,623 | 136,010 | 6,925.72 | 4,250.31 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 262,626 | 177,013 | 2,626.26 | 1,770.13 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 216,718 | 131,105 | 6,772.44 | 4,097.03 |
| set | stable | 100 | last | 1 / call | 1 | 123,581 | 37,968 | 123,581 | 37,968 |
| set | stable | 100 | len | 1 / call | 1 | 96,003 | 10,891 | 96,003 | 10,891 |
| set | stable | 100 | new-empty | 1 / call | 1 | 408,101 | 320,616 | 408,101 | 320,616 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,807,942 | 2,721,841 | 87,748.19 | 85,057.53 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,802,929 | 2,716,828 | 87,591.53 | 84,900.88 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,172,950 | 5,087,015 | 51,729.50 | 50,870.15 |
| set | stable | 100 | range-empty | 1 / call | 1 | 119,447 | 33,834 | 119,447 | 33,834 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 226,794 | 141,181 | 7,087.31 | 4,411.91 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 232,667 | 147,054 | 7,270.84 | 4,595.44 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 226,354 | 140,741 | 7,073.56 | 4,398.16 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 232,881 | 147,268 | 7,277.53 | 4,602.12 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 91,800 | 6,688 | 91,800 | 6,688 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,017,104 | 931,023 | 31,784.50 | 29,094.47 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,800,315 | 2,714,234 | 87,509.84 | 84,819.81 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,135,577 | 4,049,476 | 41,355.77 | 40,494.76 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,016,580 | 930,499 | 31,768.12 | 29,078.09 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,808,919 | 2,722,838 | 87,778.72 | 85,088.69 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,762,603 | 1,676,636 | 55,081.34 | 52,394.88 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,052,797 | 1,966,830 | 64,149.91 | 61,463.44 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 331,897 | 246,284 | 3,318.97 | 2,462.84 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 213,321 | 127,708 | 6,666.28 | 3,990.88 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 215,781 | 130,168 | 6,743.16 | 4,067.75 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,451,621 | 8,363,512 | 84,516.21 | 83,635.12 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,661,971 | 10,489,769 | 53,309.86 | 52,448.85 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 204,193 | 118,580 | 204,193 | 118,580 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,126,426 | 7,040,813 | 712.64 | 704.08 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 204,175 | 118,562 | 204,175 | 118,562 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,126,406 | 7,040,793 | 712.64 | 704.08 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 142,774,895 | 141,913,885 | 14,277.49 | 14,191.39 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,347,389 | 1,261,288 | 42,105.91 | 39,415.25 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 92,863 | 7,149 | 92,863 | 7,149 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 913,243 | 827,764 | 28,538.84 | 25,867.62 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,110,637 | 1,025,158 | 34,707.41 | 32,036.19 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 601,889,224 | 601,801,224 | 60,188.92 | 60,180.12 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 606,204,992 | 605,343,982 | 60,620.50 | 60,534.40 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 303,014,607 | 302,926,498 | 30,301.46 | 30,292.65 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 474,565,604 | 473,704,594 | 47,456.56 | 47,370.46 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,190,219 | 2,104,118 | 68,444.34 | 65,753.69 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 2,777,476 | 2,691,375 | 86,796.12 | 84,105.47 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 204,141 | 118,528 | 204,141 | 118,528 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,106,287 | 7,020,674 | 710.63 | 702.07 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,106,375 | 7,020,762 | 710.64 | 702.08 |
| set | stable | 10,000 | first | 1 / call | 1 | 204,542 | 118,929 | 204,542 | 118,929 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,095,590 | 7,009,977 | 709.56 | 701.00 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,155,681 | 7,070,068 | 715.57 | 707.01 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 592,868,454 | 592,780,454 | 59,286.85 | 59,278.05 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 913,436 | 827,957 | 28,544.88 | 25,873.66 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,110,414 | 1,024,935 | 34,700.44 | 32,029.22 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,193,807 | 2,107,840 | 68,556.47 | 65,870 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 2,766,224 | 2,680,257 | 86,444.50 | 83,758.03 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 399,385 | 313,284 | 399,385 | 313,284 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 302,927,771 | 302,839,662 | 30,292.78 | 30,283.97 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 477,158,953 | 476,297,943 | 47,715.90 | 47,629.79 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 96,339 | 11,113 | 96,339 | 11,113 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 151,036 | 65,423 | 4,719.88 | 2,044.47 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,216,267 | 7,130,654 | 721.63 | 713.07 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 219,166 | 133,553 | 6,848.94 | 4,173.53 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 182,003 | 96,390 | 5,687.59 | 3,012.19 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,561,621 | 7,476,008 | 756.16 | 747.60 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 172,297 | 86,684 | 5,384.28 | 2,708.88 |
| set | stable | 10,000 | last | 1 / call | 1 | 155,928 | 70,315 | 155,928 | 70,315 |
| set | stable | 10,000 | len | 1 / call | 1 | 96,348 | 11,122 | 96,348 | 11,122 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 408,101 | 320,502 | 408,101 | 320,502 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,136,269 | 3,050,168 | 98,008.41 | 95,317.75 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,227,879 | 3,141,778 | 100,871.22 | 98,180.56 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 592,075,800 | 590,357,090 | 59,207.58 | 59,035.71 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 129,089 | 43,476 | 129,089 | 43,476 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 150,751 | 65,138 | 4,710.97 | 2,035.56 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 177,223 | 91,610 | 5,538.22 | 2,862.81 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 150,127 | 64,514 | 4,691.47 | 2,016.06 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 176,783 | 91,170 | 5,524.47 | 2,849.06 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 92,025 | 6,799 | 92,025 | 6,799 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,582,961 | 1,496,994 | 49,467.53 | 46,781.06 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,136,516 | 3,050,549 | 98,016.12 | 95,329.66 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 526,622,511 | 525,761,501 | 52,662.25 | 52,576.15 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,582,533 | 1,496,566 | 49,454.16 | 46,767.69 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,145,120 | 3,059,153 | 98,285 | 95,598.53 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,230,272 | 2,144,171 | 69,696 | 67,005.34 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,787,421 | 2,701,320 | 87,106.91 | 84,416.25 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,846,043 | 14,760,430 | 1,484.60 | 1,476.04 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 218,363 | 132,750 | 6,823.84 | 4,148.44 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 171,138 | 85,525 | 5,348.06 | 2,672.66 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 913,979,764 | 913,891,655 | 91,397.98 | 91,389.17 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,155,863,753 | 1,154,141,733 | 57,793.19 | 57,707.09 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 207,390 | 121,777 | 207,390 | 121,777 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,145,226 | 69,059,613 | 691.45 | 690.60 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 207,372 | 121,759 | 207,372 | 121,759 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,145,206 | 69,059,593 | 691.45 | 690.60 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,230,636,245 | 2,222,198,347 | 22,306.36 | 22,221.98 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,407,008 | 1,320,907 | 43,969 | 41,278.34 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 92,863 | 7,149 | 92,863 | 7,149 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,038,185 | 952,706 | 32,443.28 | 29,772.06 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,104,205 | 1,018,726 | 34,506.41 | 31,835.19 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,205,283,313 | 6,205,195,308 | 62,052.83 | 62,051.95 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,150,567,215 | 6,142,129,317 | 61,505.67 | 61,421.29 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,131,632,383 | 3,131,544,274 | 31,316.32 | 31,315.44 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,838,491,633 | 4,830,053,735 | 48,384.92 | 48,300.54 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,587,114 | 2,501,013 | 80,847.31 | 78,156.66 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,940,651 | 2,854,550 | 91,895.34 | 89,204.69 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 207,338 | 121,725 | 207,338 | 121,725 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,945,087 | 68,859,474 | 689.45 | 688.59 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,945,175 | 68,859,562 | 689.45 | 688.60 |
| set | stable | 100,000 | first | 1 / call | 1 | 207,739 | 122,126 | 207,739 | 122,126 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,844,390 | 68,758,777 | 688.44 | 687.59 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,444,481 | 69,358,868 | 694.44 | 693.59 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,039,757,471 | 6,039,669,471 | 60,397.57 | 60,396.69 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,038,378 | 952,899 | 32,449.31 | 29,778.09 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,103,982 | 1,018,503 | 34,499.44 | 31,828.22 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,592,292 | 2,506,325 | 81,009.12 | 78,322.66 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,932,220 | 2,846,253 | 91,631.88 | 88,945.41 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 398,347 | 312,246 | 398,347 | 312,246 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,131,263,364 | 3,131,175,255 | 31,312.63 | 31,311.75 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,876,927,254 | 4,868,489,356 | 48,769.27 | 48,684.89 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 96,339 | 11,113 | 96,339 | 11,113 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 147,548 | 61,935 | 4,610.88 | 1,935.47 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,045,067 | 69,959,454 | 700.45 | 699.59 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 222,782 | 137,169 | 6,961.94 | 4,286.53 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 192,015 | 106,402 | 6,000.47 | 3,325.06 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,493,960 | 73,408,347 | 734.94 | 734.08 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 194,929 | 109,316 | 6,091.53 | 3,416.12 |
| set | stable | 100,000 | last | 1 / call | 1 | 175,156 | 89,543 | 175,156 | 89,543 |
| set | stable | 100,000 | len | 1 / call | 1 | 96,348 | 11,122 | 96,348 | 11,122 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 408,101 | 320,502 | 408,101 | 320,502 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,332,646 | 3,246,545 | 104,145.19 | 101,454.53 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,881,824 | 3,795,723 | 121,307 | 118,616.34 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,128,424,212 | 7,111,580,424 | 71,284.24 | 71,115.80 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 128,757 | 43,144 | 128,757 | 43,144 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 154,543 | 68,930 | 4,829.47 | 2,154.06 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 200,915 | 115,302 | 6,278.59 | 3,603.19 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 153,845 | 68,232 | 4,807.66 | 2,132.25 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 200,492 | 114,879 | 6,265.38 | 3,589.97 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 92,025 | 6,799 | 92,025 | 6,799 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,562,257 | 1,476,290 | 48,820.53 | 46,134.06 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,337,416 | 3,251,449 | 104,294.25 | 101,607.78 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,897,585,062 | 5,889,147,164 | 58,975.85 | 58,891.47 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,561,829 | 1,475,862 | 48,807.16 | 46,120.69 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,346,004 | 3,260,037 | 104,562.62 | 101,876.16 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,630,559 | 2,544,458 | 82,204.97 | 79,514.31 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,956,212 | 2,870,111 | 92,381.62 | 89,690.97 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,344,843 | 146,259,230 | 1,463.45 | 1,462.59 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 221,979 | 136,366 | 6,936.84 | 4,261.44 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 193,770 | 108,157 | 6,055.31 | 3,379.91 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 9,338,011,160 | 9,337,923,051 | 93,380.11 | 93,379.23 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,715,812,428 | 11,698,936,632 | 58,579.06 | 58,494.68 |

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
- Archived raw-file SHA-256: `1de073af5d46f26504d1635f2936cf496ee486e4e7a5b20eb4c436ae4096c995` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,031,539 | `4da4a5d20164ed002286b68f1d4724f541f41367bf71f13c3c57b2f72490d076` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,031,584 | `5b76d6a2a628eaaf7da29943885d3d8d5b4fa813bb247bc6f0a53834dcb97df8` |
| [blob-retained](artifacts/blob-retained.wasm) | 983,781 | `366405bc0a614edb9425ce445f7249894c9625c943738f2778bd731ed8feed96` |
| [blob-stable](artifacts/blob-stable.wasm) | 983,805 | `36f5b0900dea08dc79498afc9c76ab4eb195d59a970bdd17bdc6e1548eb94308` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,027,069 | `b2293a487eeea7c3ee83bbe46570bfd0fcc47906911eb1e49341f56e8fce50c8` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,027,122 | `1b9ddbeb0755cc389f8b9f4e93f58466d3b18045897aa8f475ceaaa3dc02fd63` |
| [cell-retained](artifacts/cell-retained.wasm) | 982,737 | `591674edba0441a294837ae011fee83ab4b605638f24c56982689e5d68b87be5` |
| [cell-stable](artifacts/cell-stable.wasm) | 982,782 | `82d765cc2c35d3dd18fc7d946b1dbfa47b84b27df41edc62731f5526b3907336` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,031,297 | `ef7f0b63b0264276cd18e1425ece42244cd6efd267efc24dbed71033da1fa8fc` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,031,342 | `3d2ef37333936474f7e8c851e3dbbb6a9ca957382ca2db762204fcabf258c62d` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,088,930 | `643f248ac6809bcf63bfa4768063e12ab8a2e60020d480e0167f364dd2259a8f` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,088,983 | `de76bc9fb2398396b08c51f022097eb6b922ad10c7dc16e1a4f458dd55189d10` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,071,288 | `94830790ea52cee3281fc47fbe8c3435ab0e0f5089a773ecb183b746b0a70f8b` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,071,341 | `9317c00b03660b55cfa7839d9c21d11fc550c32d6868aa5aa385a5bd5ad2d949` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,028,062 | `05753f6e37f1ad95c1bcd5ce8c42aa112ea5264afaf653d19035570a315b7ff2` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,028,107 | `b08725befe769391c9dc3e778547b5cd50347be1199b936fd4d7889ff809257b` |
| [map-retained](artifacts/map-retained.wasm) | 1,251,709 | `e3a6e801155456bd4a3bdc509575a04c780b7203b855c9617ac955ce1665415d` |
| [map-stable](artifacts/map-stable.wasm) | 1,250,717 | `97732f9966ae134315eef023407f8c3563945f7cb8c7a96193401418350e1089` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,086,912 | `05c62a96109a71f509512cf8ab1224e45a1676ed66e5006df1f59187b16fd110` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,086,967 | `2e0223ddf936ac8ca0db4e4e6b730d2d4b0758d483c43abf1ee9e7e295c735be` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,079,582 | `47ea074ec52de5533c4c58a059cdf386eee2bb73bb595fc15ffab52b1248beee` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,079,635 | `d46feca7ca7f6b3f19b4c8cb2a9071853a1e7a99722f17ad188002ad4e99f8ef` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,010,188 | `d02ffdad3c6562b0544619a02c76931ea763fd65cfed2be5faa432894e79480a` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,010,212 | `c75a311123856b0e3e9bdca2f11860c8cccb04872b38230d1500511a9d7a631f` |
| [set-retained](artifacts/set-retained.wasm) | 1,177,896 | `8c898a63a4e3accc23ba08bf602b1de775259d5673ac236eccd564fbfb46087d` |
| [set-stable](artifacts/set-stable.wasm) | 1,177,968 | `210528439178a5cb11be7d1511fd5c4127c011e764d33e0a67ab6df440462646` |
