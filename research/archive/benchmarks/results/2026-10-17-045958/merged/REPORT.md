# cdk-rsx collection API benchmark — 2026-10-17 05:06:13 UTC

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 323,975 | 238,457 | 10,124.22 | 7,451.78 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 178,999 | 93,481 | 178,999 | 93,481 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 95,340 | 10,450 | 95,340 | 10,450 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 171,757 | 86,867 | 5,367.41 | 2,714.59 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 97,262 | 12,372 | 97,262 | 12,372 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 95,568 | 10,678 | 95,568 | 10,678 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 95,222 | 10,332 | 95,222 | 10,332 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 123,119 | 38,229 | 2,414.10 | 749.59 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 147,999 | 63,109 | 1,479.99 | 631.09 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,112 | 38,222 | 2,413.96 | 749.45 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 147,992 | 63,102 | 1,479.92 | 631.02 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,141 | 38,251 | 2,414.53 | 750.02 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,021 | 63,131 | 1,480.21 | 631.31 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 96,086 | 11,196 | 96,086 | 11,196 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,714 | 27,824 | 3,522.31 | 869.50 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 146,332 | 61,442 | 1,463.32 | 614.42 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,177 | 27,287 | 3,505.53 | 852.72 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,236 | 17,346 | 3,194.88 | 542.06 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 97,002 | 12,112 | 97,002 | 12,112 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 96,717 | 11,827 | 96,717 | 11,827 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 145,986 | 61,096 | 1,459.86 | 610.96 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,133 | 27,243 | 3,504.16 | 851.34 |
| append-log | retained | 100 | len | 1 / call | 1 | 95,231 | 10,341 | 95,231 | 10,341 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 95,340 | 10,450 | 95,340 | 10,450 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 659,392 | 573,994 | 6,593.92 | 5,739.94 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 216,292 | 130,774 | 2,162.92 | 1,307.74 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,469 | 102,951 | 5,889.66 | 3,217.22 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,354 | 9,836 | 95,354 | 9,836 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,625 | 93,107 | 178,625 | 93,107 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 94,941 | 10,051 | 94,941 | 10,051 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 101,889 | 16,999 | 3,184.03 | 531.22 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,452 | 13,562 | 12,306.50 | 1,695.25 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 485,262 | 399,744 | 15,164.44 | 12,492 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 348,991 | 263,473 | 348,991 | 263,473 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 95,340 | 10,450 | 95,340 | 10,450 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,873 | 262,983 | 10,871.03 | 8,218.22 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,624 | 92,734 | 177,624 | 92,734 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,568 | 10,678 | 95,568 | 10,678 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 95,342 | 10,452 | 95,342 | 10,452 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,737,541 | 2,652,651 | 547.40 | 530.42 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,377,261 | 5,292,371 | 537.73 | 529.24 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,737,534 | 2,652,644 | 547.40 | 530.42 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,377,254 | 5,292,364 | 537.73 | 529.24 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,737,563 | 2,652,673 | 547.40 | 530.43 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,377,283 | 5,292,393 | 537.73 | 529.24 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,086 | 11,196 | 96,086 | 11,196 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,076 | 108,186 | 6,033.62 | 3,380.81 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,286,494 | 5,201,604 | 528.65 | 520.16 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,177 | 27,287 | 3,505.53 | 852.72 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,511 | 97,621 | 5,703.47 | 3,050.66 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,364 | 92,474 | 177,364 | 92,474 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 177,079 | 92,189 | 177,079 | 92,189 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,177,248 | 5,092,358 | 517.72 | 509.24 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,495 | 107,605 | 6,015.47 | 3,362.66 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 95,351 | 10,461 | 95,351 | 10,461 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 95,340 | 10,450 | 95,340 | 10,450 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,637,278 | 50,929,440 | 5,263.73 | 5,092.94 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 270,543 | 185,025 | 1,056.81 | 722.75 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,450 | 105,932 | 5,982.81 | 3,310.38 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,354 | 9,836 | 95,354 | 9,836 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,625 | 93,107 | 178,625 | 93,107 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 94,941 | 10,051 | 94,941 | 10,051 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,164 | 97,274 | 5,692.62 | 3,039.81 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,452 | 93,562 | 22,306.50 | 11,695.25 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 645,662 | 560,144 | 20,176.94 | 17,504.50 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 338,999 | 253,481 | 338,999 | 253,481 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 95,340 | 10,450 | 95,340 | 10,450 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,398,733 | 1,313,843 | 43,710.41 | 41,057.59 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,986 | 173,096 | 257,986 | 173,096 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,568 | 10,678 | 95,568 | 10,678 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 95,342 | 10,452 | 95,342 | 10,452 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,260,667 | 26,175,777 | 525.20 | 523.51 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,503,095 | 52,418,205 | 525.03 | 524.18 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,260,660 | 26,175,770 | 525.20 | 523.50 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,503,088 | 52,418,198 | 525.03 | 524.18 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,260,689 | 26,175,799 | 525.20 | 523.51 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,503,117 | 52,418,227 | 525.03 | 524.18 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,086 | 11,196 | 96,086 | 11,196 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,438 | 188,548 | 8,544.94 | 5,892.12 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,602,328 | 51,517,438 | 516.02 | 515.17 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,177 | 27,287 | 3,505.53 | 852.72 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,432 | 177,542 | 8,201 | 5,548.19 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,726 | 172,836 | 257,726 | 172,836 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,441 | 172,551 | 257,441 | 172,551 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,503,082 | 50,418,192 | 505.03 | 504.18 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,857 | 187,967 | 8,526.78 | 5,873.97 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 95,351 | 10,461 | 95,351 | 10,461 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 95,340 | 10,450 | 95,340 | 10,450 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 556,465,484 | 539,729,006 | 5,564.65 | 5,397.29 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 353,919 | 268,401 | 1,382.50 | 1,048.44 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 271,872 | 186,354 | 8,496 | 5,823.56 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,354 | 9,836 | 95,354 | 9,836 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,625 | 93,107 | 178,625 | 93,107 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 94,941 | 10,051 | 94,941 | 10,051 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,085 | 177,195 | 8,190.16 | 5,537.34 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,452 | 93,562 | 22,306.50 | 11,695.25 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 479,061 | 393,207 | 14,970.66 | 12,287.72 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 339,720 | 253,980 | 339,720 | 253,980 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 96,060 | 10,948 | 96,060 | 10,948 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,315 | 167,089 | 7,884.84 | 5,221.53 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 177,910 | 92,798 | 177,910 | 92,798 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 96,288 | 11,176 | 96,288 | 11,176 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 96,053 | 10,941 | 96,053 | 10,941 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 208,879 | 123,767 | 4,095.67 | 2,426.80 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 238,767 | 153,655 | 2,387.67 | 1,536.55 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,872 | 123,760 | 4,095.53 | 2,426.67 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,760 | 153,648 | 2,387.60 | 1,536.48 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,897 | 123,776 | 4,096.02 | 2,426.98 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,785 | 153,664 | 2,387.85 | 1,536.64 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 176,943 | 91,717 | 176,943 | 91,717 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,723 | 111,497 | 6,147.59 | 3,484.28 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 237,325 | 152,099 | 2,373.25 | 1,520.99 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,274 | 111,048 | 6,133.56 | 3,470.25 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,749 | 99,529 | 5,773.41 | 3,110.28 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 177,546 | 92,434 | 177,546 | 92,434 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 177,486 | 92,260 | 177,486 | 92,260 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,754 | 151,642 | 2,367.54 | 1,516.42 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,142 | 110,916 | 6,129.44 | 3,466.12 |
| append-log | stable | 100 | len | 1 / call | 1 | 96,062 | 10,950 | 96,062 | 10,950 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 96,060 | 10,948 | 96,060 | 10,948 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 794,511 | 708,777 | 7,945.11 | 7,087.77 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 373,542 | 287,802 | 3,735.42 | 2,878.02 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,254 | 262,514 | 10,882.94 | 8,203.56 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 96,256 | 10,516 | 96,256 | 10,516 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,346 | 253,606 | 339,346 | 253,606 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 95,886 | 10,660 | 95,886 | 10,660 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,402 | 99,182 | 5,762.56 | 3,099.44 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,240 | 94,027 | 22,405 | 11,753.38 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 640,121 | 554,267 | 20,003.78 | 17,320.84 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 508,739 | 422,885 | 508,739 | 422,885 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 96,285 | 11,059 | 96,285 | 11,059 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,772 | 259,546 | 10,774.12 | 8,110.81 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,409 | 93,183 | 178,409 | 93,183 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,513 | 11,287 | 96,513 | 11,287 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 96,287 | 11,061 | 96,287 | 11,061 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,324,774 | 3,239,548 | 664.82 | 647.78 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,390,662 | 6,305,436 | 639.07 | 630.54 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,324,767 | 3,239,541 | 664.82 | 647.78 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,390,655 | 6,305,429 | 639.07 | 630.54 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,324,571 | 3,239,459 | 664.78 | 647.76 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,390,459 | 6,305,347 | 639.05 | 630.53 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,943 | 91,717 | 176,943 | 91,717 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 276,997 | 191,771 | 8,656.16 | 5,992.84 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,299,895 | 6,214,669 | 629.99 | 621.47 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,274 | 111,048 | 6,133.56 | 3,470.25 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,461 | 179,235 | 8,264.41 | 5,601.09 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 178,045 | 92,819 | 178,045 | 92,819 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,760 | 92,534 | 177,760 | 92,534 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,190,649 | 6,105,423 | 619.06 | 610.54 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,416 | 191,190 | 8,638 | 5,974.69 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 96,296 | 11,070 | 96,296 | 11,070 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 96,285 | 11,059 | 96,285 | 11,059 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,743,400 | 51,028,502 | 5,274.34 | 5,102.85 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 423,403 | 337,549 | 1,653.92 | 1,318.55 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 350,960 | 265,106 | 10,967.50 | 8,284.56 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 96,481 | 10,627 | 96,481 | 10,627 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,571 | 253,717 | 339,571 | 253,717 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 95,886 | 10,660 | 95,886 | 10,660 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,114 | 178,888 | 8,253.56 | 5,590.25 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,355 | 94,243 | 22,419.38 | 11,780.38 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,433 | 554,579 | 20,013.53 | 17,330.59 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 419,945 | 334,091 | 419,945 | 334,091 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 96,285 | 11,059 | 96,285 | 11,059 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,992 | 827,766 | 28,531 | 25,867.69 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,683 | 173,457 | 258,683 | 173,457 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,513 | 11,287 | 96,513 | 11,287 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 96,287 | 11,061 | 96,287 | 11,061 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,404,084 | 31,318,858 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,628,952 | 62,543,726 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,404,077 | 31,318,851 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,628,945 | 62,543,719 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,403,881 | 31,318,769 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,628,749 | 62,543,637 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,943 | 91,717 | 176,943 | 91,717 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,271 | 192,045 | 8,664.72 | 6,001.41 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,728,185 | 61,642,959 | 617.28 | 616.43 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,274 | 111,048 | 6,133.56 | 3,470.25 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,230 | 179,004 | 8,257.19 | 5,593.88 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,319 | 173,093 | 258,319 | 173,093 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 258,034 | 172,808 | 258,034 | 172,808 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,628,939 | 60,543,713 | 606.29 | 605.44 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,690 | 191,464 | 8,646.56 | 5,983.25 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 96,296 | 11,070 | 96,296 | 11,070 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 96,285 | 11,059 | 96,285 | 11,059 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 565,571,079 | 548,764,885 | 5,655.71 | 5,487.65 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 506,075 | 420,221 | 1,976.86 | 1,641.49 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,294 | 345,440 | 13,477.94 | 10,795 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 96,481 | 10,627 | 96,481 | 10,627 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,571 | 253,717 | 339,571 | 253,717 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 95,886 | 10,660 | 95,886 | 10,660 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 263,883 | 178,657 | 8,246.34 | 5,583.03 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,355 | 94,243 | 22,419.38 | 11,780.38 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,661 | 97,256 | 182,661 | 97,256 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 391,752 | 306,082 | 24.48 | 19.13 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 93,667 | 8,625 | 93,667 | 8,625 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 95,026 | 10,211 | 95,026 | 10,211 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 119,404 | 34,216 | 1,194.04 | 342.16 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 107,500 | 22,312 | 1,075 | 223.12 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 103,496 | 18,308 | 1,617.12 | 286.06 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 96,577 | 11,762 | 96,577 | 11,762 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 104,235 | 19,036 | 2,084.70 | 380.72 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 95,397 | 10,582 | 95,397 | 10,582 |
| blob | retained | 100 | finish | 1 / call | 1 | 175,091 | 90,049 | 175,091 | 90,049 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 93,631 | 8,589 | 93,631 | 8,589 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 95,301 | 10,486 | 95,301 | 10,486 |
| blob | retained | 100 | len | 1 / call | 1 | 95,309 | 10,494 | 95,309 | 10,494 |
| blob | retained | 100 | populate | 100 / byte | 1 | 381,419 | 295,904 | 3,814.19 | 2,959.04 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 103,007 | 17,819 | 6,437.94 | 1,113.69 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 95,706 | 10,891 | 95,706 | 10,891 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 103,447 | 18,259 | 1,616.36 | 285.30 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 103,903 | 18,715 | 1,039.03 | 187.15 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 103,385 | 18,197 | 2,067.70 | 363.94 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 96,375 | 11,560 | 96,375 | 11,560 |
| blob | retained | 100 | stats | 1 / call | 1 | 95,234 | 10,419 | 95,234 | 10,419 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 343,140 | 257,487 | 343,140 | 257,487 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 391,735 | 306,082 | 24.48 | 19.13 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 94,163 | 8,867 | 94,163 | 8,867 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 95,522 | 10,453 | 95,522 | 10,453 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,347 | 213,159 | 29.83 | 21.32 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,651 | 210,463 | 29.57 | 21.05 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 103,485 | 18,297 | 1,616.95 | 285.89 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 96,577 | 11,762 | 96,577 | 11,762 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 104,974 | 19,786 | 820.11 | 154.58 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 95,397 | 10,582 | 95,397 | 10,582 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 175,587 | 90,291 | 175,587 | 90,291 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 93,631 | 8,589 | 93,631 | 8,589 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 95,301 | 10,486 | 95,301 | 10,486 |
| blob | retained | 10,000 | len | 1 / call | 1 | 95,309 | 10,494 | 95,309 | 10,494 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 391,453 | 305,673 | 39.15 | 30.57 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 182,996 | 97,808 | 11,437.25 | 6,113 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 95,706 | 10,891 | 95,706 | 10,891 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 103,436 | 18,248 | 1,616.19 | 285.12 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 297,514 | 212,208 | 29.75 | 21.22 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 104,172 | 18,984 | 813.84 | 148.31 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 96,366 | 11,551 | 96,366 | 11,551 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 95,234 | 10,419 | 95,234 | 10,419 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,176 | 257,507 | 343,176 | 257,507 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 391,771 | 306,102 | 24.49 | 19.13 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 94,163 | 8,867 | 94,163 | 8,867 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 95,522 | 10,453 | 95,522 | 10,453 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,333,629 | 1,248,186 | 13.34 | 12.48 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,465,113 | 1,379,670 | 14.65 | 13.80 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 103,974 | 18,531 | 1,624.59 | 289.55 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,069 | 12,000 | 97,069 | 12,000 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,252 | 99,809 | 1,447.28 | 779.76 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 95,884 | 10,815 | 95,884 | 10,815 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,587 | 90,291 | 175,587 | 90,291 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 94,127 | 8,831 | 94,127 | 8,831 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 95,775 | 10,706 | 95,775 | 10,706 |
| blob | retained | 100,000 | len | 1 / call | 1 | 95,783 | 10,714 | 95,783 | 10,714 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,192,196 | 2,591,774 | 31.92 | 25.92 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,609 | 105,166 | 1,489.13 | 821.61 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 96,194 | 11,125 | 96,194 | 11,125 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 103,925 | 18,482 | 1,623.83 | 288.78 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,781,632 | 1,696,189 | 17.82 | 16.96 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 184,675 | 99,232 | 1,442.77 | 775.25 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 96,875 | 11,806 | 96,875 | 11,806 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 95,708 | 10,639 | 95,708 | 10,639 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,008 | 257,381 | 343,008 | 257,381 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,246 | 465,240 | 34.45 | 29.08 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 94,595 | 9,331 | 94,595 | 9,331 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 95,772 | 10,735 | 95,772 | 10,735 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 199,878 | 114,354 | 1,998.78 | 1,143.54 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 187,974 | 102,450 | 1,879.74 | 1,024.50 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 183,970 | 98,446 | 2,874.53 | 1,538.22 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 97,612 | 12,461 | 97,612 | 12,461 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 184,709 | 99,174 | 3,694.18 | 1,983.48 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 96,432 | 11,281 | 96,432 | 11,281 |
| blob | stable | 100 | finish | 1 / call | 1 | 176,019 | 90,755 | 176,019 | 90,755 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 94,784 | 9,406 | 94,784 | 9,406 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 96,336 | 11,185 | 96,336 | 11,185 |
| blob | stable | 100 | len | 1 / call | 1 | 96,344 | 11,193 | 96,344 | 11,193 |
| blob | stable | 100 | populate | 100 / byte | 1 | 375,128 | 289,277 | 3,751.28 | 2,892.77 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,250 | 97,732 | 11,453.12 | 6,108.25 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 96,741 | 11,590 | 96,741 | 11,590 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 183,921 | 98,397 | 2,873.77 | 1,537.45 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 184,371 | 98,739 | 1,843.71 | 987.39 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 183,628 | 98,110 | 3,672.56 | 1,962.20 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 97,410 | 12,259 | 97,410 | 12,259 |
| blob | stable | 100 | stats | 1 / call | 1 | 96,269 | 11,118 | 96,269 | 11,118 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 343,712 | 257,723 | 343,712 | 257,723 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 551,229 | 465,240 | 34.45 | 29.08 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 95,316 | 9,684 | 95,316 | 9,684 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 96,493 | 11,088 | 96,493 | 11,088 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,821 | 213,297 | 29.88 | 21.33 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,651 | 210,127 | 29.57 | 21.01 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 183,959 | 98,435 | 2,874.36 | 1,538.05 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 97,612 | 12,461 | 97,612 | 12,461 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,448 | 99,924 | 1,448.81 | 780.66 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 96,432 | 11,281 | 96,432 | 11,281 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 176,740 | 91,108 | 176,740 | 91,108 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 94,784 | 9,406 | 94,784 | 9,406 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 96,336 | 11,185 | 96,336 | 11,185 |
| blob | stable | 10,000 | len | 1 / call | 1 | 96,344 | 11,193 | 96,344 | 11,193 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 385,162 | 299,046 | 38.52 | 29.90 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,239 | 97,721 | 11,452.44 | 6,107.56 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 96,741 | 11,590 | 96,741 | 11,590 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 183,910 | 98,386 | 2,873.59 | 1,537.28 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 297,988 | 212,346 | 29.80 | 21.23 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 184,415 | 98,897 | 1,440.74 | 772.63 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 97,401 | 12,250 | 97,401 | 12,250 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 96,269 | 11,118 | 96,269 | 11,118 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,748 | 337,743 | 423,748 | 337,743 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,417 | 628,412 | 44.65 | 39.28 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 95,316 | 9,684 | 95,316 | 9,684 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 96,493 | 11,088 | 96,493 | 11,088 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,411,705 | 1,325,939 | 14.12 | 13.26 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,537,501 | 1,451,735 | 15.38 | 14.52 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 184,444 | 98,678 | 2,881.94 | 1,541.84 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,875 | 12,575 | 97,875 | 12,575 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 265,501 | 179,827 | 2,074.23 | 1,404.90 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 96,690 | 11,390 | 96,690 | 11,390 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 176,740 | 91,108 | 176,740 | 91,108 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 95,280 | 9,648 | 95,280 | 9,648 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 96,705 | 11,414 | 96,705 | 11,414 |
| blob | stable | 100,000 | len | 1 / call | 1 | 96,713 | 11,422 | 96,713 | 11,422 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,971,117 | 3,368,252 | 39.71 | 33.68 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,712 | 104,933 | 1,489.94 | 819.79 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 97,219 | 11,833 | 97,219 | 11,833 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 184,389 | 98,629 | 2,881.08 | 1,541.08 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,859,708 | 1,773,942 | 18.60 | 17.74 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 265,177 | 179,398 | 2,071.70 | 1,401.55 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 97,681 | 12,381 | 97,681 | 12,381 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 96,638 | 11,347 | 96,638 | 11,347 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 95,223 | 10,333 | 95,223 | 10,333 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 175,699 | 90,309 | 175,699 | 90,309 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 183,880 | 98,637 | 5,746.25 | 3,082.41 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 99,278 | 14,004 | 99,278 | 14,004 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 171,340 | 86,097 | 5,354.38 | 2,690.53 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,544,472 | 9,458,955 | 2,330.19 | 2,309.32 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 98,894 | 13,620 | 98,894 | 13,620 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 174,877 | 89,248 | 5,464.91 | 2,789 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 316,413 | 230,784 | 9,887.91 | 7,212 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 180,444 | 94,681 | 180,444 | 94,681 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 98,520 | 12,746 | 98,520 | 12,746 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 180,443 | 94,669 | 180,443 | 94,669 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 95,218 | 10,328 | 95,218 | 10,328 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 257,452 | 170,177 | 257,452 | 170,177 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 655,497 | 569,754 | 6,554.97 | 5,697.54 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 257,549 | 170,274 | 257,549 | 170,274 |
| bloom-filter | retained | 10,000 | capacity | 1 / calls | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| bloom-filter | retained | 10,000 | clear | 1 / calls | 1 | 175,699 | 90,309 | 175,699 | 90,309 |
| bloom-filter | retained | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 184,037 | 98,908 | 5,751.16 | 3,090.88 |
| bloom-filter | retained | 10,000 | contains_hit_single | 1 / queries | 1 | 99,278 | 14,004 | 99,278 | 14,004 |
| bloom-filter | retained | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 171,623 | 86,494 | 5,363.22 | 2,702.94 |
| bloom-filter | retained | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,628,834 | 9,543,317 | 2,350.79 | 2,329.91 |
| bloom-filter | retained | 10,000 | contains_miss_single | 1 / absent queries | 1 | 98,831 | 13,557 | 98,831 | 13,557 |
| bloom-filter | retained | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 175,081 | 89,307 | 5,471.28 | 2,790.84 |
| bloom-filter | retained | 10,000 | extend_new32 | 32 / insertions | 1 | 316,617 | 230,843 | 9,894.28 | 7,213.84 |
| bloom-filter | retained | 10,000 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 10,000 | insert_after_clear | 1 / insertions | 1 | 180,453 | 94,690 | 180,453 | 94,690 |
| bloom-filter | retained | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 98,520 | 12,746 | 98,520 | 12,746 |
| bloom-filter | retained | 10,000 | insert_new_single | 1 / insertions | 1 | 180,443 | 94,669 | 180,443 | 94,669 |
| bloom-filter | retained | 10,000 | is_empty_cleared | 1 / calls | 1 | 95,329 | 10,439 | 95,329 | 10,439 |
| bloom-filter | retained | 10,000 | is_empty_populated | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 10,000 | new_empty | 1 / calls | 1 | 417,452 | 330,177 | 417,452 | 330,177 |
| bloom-filter | retained | 10,000 | populate | 10,000 / insertion | 20 | 51,278,930 | 49,564,004 | 5,127.89 | 4,956.40 |
| bloom-filter | retained | 10,000 | with_config | 1 / calls | 1 | 417,549 | 330,274 | 417,549 | 330,274 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 175,699 | 90,309 | 175,699 | 90,309 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 434,053 | 348,924 | 13,564.16 | 10,903.88 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 179,591 | 94,317 | 179,591 | 94,317 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 421,324 | 336,195 | 13,166.38 | 10,506.09 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 11,081,154 | 10,995,637 | 2,705.36 | 2,684.48 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,144 | 93,870 | 179,144 | 93,870 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 425,033 | 339,259 | 13,282.28 | 10,601.84 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 806,569 | 720,795 | 25,205.28 | 22,524.84 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 340,764 | 255,001 | 340,764 | 255,001 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 178,831 | 93,057 | 178,831 | 93,057 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 340,754 | 254,980 | 340,754 | 254,980 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 95,329 | 10,439 | 95,329 | 10,439 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 249,828 | 162,553 | 249,828 | 162,553 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 605,004,981 | 588,198,422 | 6,050.05 | 5,881.98 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 249,925 | 162,650 | 249,925 | 162,650 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 96,274 | 11,048 | 96,274 | 11,048 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 176,932 | 91,206 | 176,932 | 91,206 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 260,206 | 174,627 | 8,131.44 | 5,457.09 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 179,996 | 94,386 | 179,996 | 94,386 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 247,666 | 162,087 | 7,739.56 | 5,065.22 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,925,433 | 8,839,580 | 2,179.06 | 2,158.10 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 179,612 | 94,002 | 179,612 | 94,002 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 250,515 | 164,550 | 7,828.59 | 5,142.19 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 469,075 | 383,110 | 14,658.59 | 11,972.19 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 96,322 | 11,096 | 96,322 | 11,096 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,251 | 255,152 | 341,251 | 255,152 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,420 | 93,310 | 179,420 | 93,310 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,250 | 255,140 | 341,250 | 255,140 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 96,389 | 11,163 | 96,389 | 11,163 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 96,269 | 11,043 | 96,269 | 11,043 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 408,011 | 320,400 | 408,011 | 320,400 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 789,633 | 703,554 | 7,896.33 | 7,035.54 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 408,108 | 320,497 | 408,108 | 320,497 |
| bloom-filter | stable | 10,000 | capacity | 1 / calls | 1 | 96,394 | 11,168 | 96,394 | 11,168 |
| bloom-filter | stable | 10,000 | clear | 1 / calls | 1 | 176,932 | 91,206 | 176,932 | 91,206 |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 259,942 | 174,477 | 8,123.19 | 5,452.41 |
| bloom-filter | stable | 10,000 | contains_hit_single | 1 / queries | 1 | 179,996 | 94,386 | 179,996 | 94,386 |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 247,528 | 162,063 | 7,735.25 | 5,064.47 |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,928,973 | 8,843,120 | 2,179.93 | 2,158.96 |
| bloom-filter | stable | 10,000 | contains_miss_single | 1 / absent queries | 1 | 179,549 | 93,939 | 179,549 | 93,939 |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 250,566 | 164,570 | 7,830.19 | 5,142.81 |
| bloom-filter | stable | 10,000 | extend_new32 | 32 / insertions | 1 | 469,126 | 383,130 | 14,660.19 | 11,972.81 |
| bloom-filter | stable | 10,000 | info | 1 / calls | 1 | 96,322 | 11,096 | 96,322 | 11,096 |
| bloom-filter | stable | 10,000 | insert_after_clear | 1 / insertions | 1 | 341,031 | 255,037 | 341,031 | 255,037 |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 179,420 | 93,310 | 179,420 | 93,310 |
| bloom-filter | stable | 10,000 | insert_new_single | 1 / insertions | 1 | 341,250 | 255,140 | 341,250 | 255,140 |
| bloom-filter | stable | 10,000 | is_empty_cleared | 1 / calls | 1 | 96,151 | 11,030 | 96,151 | 11,030 |
| bloom-filter | stable | 10,000 | is_empty_populated | 1 / calls | 1 | 96,389 | 11,163 | 96,389 | 11,163 |
| bloom-filter | stable | 10,000 | new_empty | 1 / calls | 1 | 408,015 | 320,404 | 408,015 | 320,404 |
| bloom-filter | stable | 10,000 | populate | 10,000 / insertion | 20 | 48,635,071 | 46,913,074 | 4,863.51 | 4,691.31 |
| bloom-filter | stable | 10,000 | with_config | 1 / calls | 1 | 408,112 | 320,501 | 408,112 | 320,501 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 96,394 | 11,168 | 96,394 | 11,168 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 176,932 | 91,206 | 176,932 | 91,206 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 427,142 | 341,677 | 13,348.19 | 10,677.41 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 180,221 | 94,611 | 180,221 | 94,611 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 494,413 | 408,948 | 15,450.41 | 12,779.62 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,100,845 | 10,014,992 | 2,466.03 | 2,445.07 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,774 | 94,164 | 179,774 | 94,164 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 417,702 | 331,706 | 13,053.19 | 10,365.81 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,262 | 870,266 | 29,883.19 | 27,195.81 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 96,322 | 11,096 | 96,322 | 11,096 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,254 | 335,260 | 421,254 | 335,260 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,643 | 93,533 | 179,643 | 93,533 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,473 | 335,363 | 421,473 | 335,363 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 96,151 | 11,030 | 96,151 | 11,030 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 96,389 | 11,163 | 96,389 | 11,163 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 408,015 | 320,404 | 408,015 | 320,404 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 601,110,279 | 584,234,004 | 6,011.10 | 5,842.34 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 408,112 | 320,501 | 408,112 | 320,501 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,468 | 98,655 | 1,844.68 | 986.55 |
| cell | retained | 100 | get | 100 / byte | 1 | 99,938 | 14,678 | 999.38 | 146.78 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,440 | 100,919 | 186,440 | 100,919 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 201,672 | 115,869 | 201,672 | 115,869 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 184,795 | 98,992 | 184,795 | 98,992 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 181,731 | 96,281 | 181,731 | 96,281 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 197,992 | 112,189 | 197,992 | 112,189 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 180,990 | 95,200 | 180,990 | 95,200 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,620 | 95,807 | 181,620 | 95,807 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 474,780 | 388,967 | 47.48 | 38.90 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 278,572 | 193,312 | 27.86 | 19.33 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 373,486 | 287,965 | 373,486 | 287,965 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 473,978 | 387,900 | 473,978 | 387,900 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 473,054 | 386,976 | 473,054 | 386,976 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 181,731 | 96,281 | 181,731 | 96,281 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 371,305 | 285,227 | 371,305 | 285,227 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 370,381 | 284,303 | 370,381 | 284,303 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 196,113 | 110,035 | 196,113 | 110,035 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,307,280 | 2,221,467 | 23.07 | 22.21 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,418,572 | 1,333,312 | 14.19 | 13.33 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,222,716 | 1,137,195 | 1,222,716 | 1,137,195 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,603,978 | 2,517,900 | 2,603,978 | 2,517,900 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,603,054 | 2,516,976 | 2,603,054 | 2,516,976 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 341,731 | 256,281 | 341,731 | 256,281 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,281,305 | 1,195,227 | 1,281,305 | 1,195,227 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,381 | 1,194,303 | 1,280,381 | 1,194,303 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 971,113 | 885,035 | 971,113 | 885,035 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,344 | 260,195 | 3,463.44 | 2,601.95 |
| cell | stable | 100 | get | 100 / byte | 1 | 181,694 | 96,098 | 1,816.94 | 960.98 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,153 | 262,296 | 348,153 | 262,296 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 364,575 | 278,436 | 364,575 | 278,436 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,325 | 261,186 | 347,325 | 261,186 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 344,577 | 258,791 | 344,577 | 258,791 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 359,232 | 273,093 | 359,232 | 273,093 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,625 | 255,499 | 341,625 | 255,499 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,476 | 256,340 | 342,476 | 256,340 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 656,943 | 570,780 | 65.69 | 57.08 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 380,643 | 295,033 | 38.06 | 29.50 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 533,125 | 447,268 | 533,125 | 447,268 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 815,629 | 729,361 | 815,629 | 729,361 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 814,705 | 728,437 | 814,705 | 728,437 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 342,277 | 256,491 | 342,277 | 256,491 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 531,940 | 445,640 | 531,940 | 445,640 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 531,016 | 444,716 | 531,016 | 444,716 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 356,748 | 270,448 | 356,748 | 270,448 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,909,443 | 2,823,280 | 29.09 | 28.23 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,020,643 | 1,935,033 | 20.21 | 19.35 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,363 | 1,294,506 | 1,380,363 | 1,294,506 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,045,629 | 2,959,361 | 3,045,629 | 2,959,361 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,044,705 | 2,958,437 | 3,044,705 | 2,958,437 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,277 | 416,491 | 502,277 | 416,491 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,361,940 | 1,275,640 | 1,361,940 | 1,275,640 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,361,016 | 1,274,716 | 1,361,016 | 1,274,716 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 1,051,748 | 965,448 | 1,051,748 | 965,448 |
| deque | retained | 100 | back | 1 / entry | 1 | 96,622 | 11,732 | 96,622 | 11,732 |
| deque | retained | 100 | front | 1 / entry | 1 | 96,596 | 11,706 | 96,596 | 11,706 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,807 | 85,917 | 5,337.72 | 2,684.91 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 97,242 | 12,352 | 97,242 | 12,352 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 95,531 | 10,641 | 95,531 | 10,641 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 95,197 | 10,307 | 95,197 | 10,307 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 123,237 | 38,347 | 2,416.41 | 751.90 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 148,166 | 63,276 | 1,481.66 | 632.76 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,230 | 38,340 | 2,416.27 | 751.76 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 148,159 | 63,269 | 1,481.59 | 632.69 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,259 | 38,369 | 2,416.84 | 752.33 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,188 | 63,298 | 1,481.88 | 632.98 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 96,155 | 11,265 | 96,155 | 11,265 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,815 | 27,925 | 3,525.47 | 872.66 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 146,531 | 61,641 | 1,465.31 | 616.41 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,308 | 27,418 | 3,509.62 | 856.81 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,287 | 17,397 | 3,196.47 | 543.66 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 97,048 | 12,158 | 97,048 | 12,158 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 96,763 | 11,873 | 96,763 | 11,873 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 146,153 | 61,263 | 1,461.53 | 612.63 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,216 | 27,326 | 3,506.75 | 853.94 |
| deque | retained | 100 | len | 1 / call | 1 | 95,204 | 10,314 | 95,204 | 10,314 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,285 | 228,814 | 9,821.41 | 7,150.44 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,474 | 93,003 | 178,474 | 93,003 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,379 | 237,908 | 10,105.59 | 7,434.62 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 178,895 | 93,424 | 178,895 | 93,424 |
| deque | retained | 100 | populate | 100 / entry | 1 | 639,915 | 554,699 | 6,399.15 | 5,546.99 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,383 | 231,912 | 9,918.22 | 7,247.25 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 178,155 | 92,684 | 178,155 | 92,684 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,769 | 246,298 | 10,367.78 | 7,696.81 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,616 | 93,145 | 178,616 | 93,145 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,480 | 17,590 | 3,202.50 | 549.69 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,044 | 14,154 | 12,380.50 | 1,769.25 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 216,479 | 131,008 | 2,164.79 | 1,310.08 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,426 | 102,955 | 5,888.31 | 3,217.34 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,452 | 92,981 | 178,452 | 92,981 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 176,742 | 91,852 | 176,742 | 91,852 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 96,716 | 11,826 | 96,716 | 11,826 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 346,923 | 262,033 | 10,841.34 | 8,188.53 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,604 | 92,714 | 177,604 | 92,714 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,531 | 10,641 | 95,531 | 10,641 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,742,609 | 2,657,719 | 548.41 | 531.44 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,387,328 | 5,302,438 | 538.73 | 530.24 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,742,602 | 2,657,712 | 548.41 | 531.44 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,387,321 | 5,302,431 | 538.73 | 530.24 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,742,631 | 2,657,741 | 548.42 | 531.44 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,387,350 | 5,302,460 | 538.74 | 530.25 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,155 | 11,265 | 96,155 | 11,265 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,177 | 108,287 | 6,036.78 | 3,383.97 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,296,593 | 5,211,703 | 529.66 | 521.17 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,308 | 27,418 | 3,509.62 | 856.81 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,562 | 97,672 | 5,705.06 | 3,052.25 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,410 | 92,520 | 177,410 | 92,520 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 177,125 | 92,235 | 177,125 | 92,235 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,187,315 | 5,102,425 | 518.73 | 510.24 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,578 | 107,688 | 6,018.06 | 3,365.25 |
| deque | retained | 10,000 | len | 1 / call | 1 | 95,324 | 10,434 | 95,324 | 10,434 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 476,128 | 390,657 | 14,879 | 12,208.03 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,594 | 173,123 | 258,594 | 173,123 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 326,571 | 241,100 | 10,205.34 | 7,534.38 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 178,895 | 93,424 | 178,895 | 93,424 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,172,295 | 49,465,645 | 5,117.23 | 4,946.56 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 477,789 | 392,318 | 14,930.91 | 12,259.94 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 348,147 | 262,676 | 348,147 | 262,676 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 492,175 | 406,704 | 15,380.47 | 12,709.50 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,616 | 93,145 | 178,616 | 93,145 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,755 | 97,865 | 5,711.09 | 3,058.28 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,044 | 94,154 | 22,380.50 | 11,769.25 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 271,410 | 185,939 | 1,060.20 | 726.32 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,407 | 105,936 | 5,981.47 | 3,310.50 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,452 | 92,981 | 178,452 | 92,981 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 176,742 | 91,852 | 176,742 | 91,852 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 96,716 | 11,826 | 96,716 | 11,826 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,783 | 1,312,893 | 43,680.72 | 41,027.91 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,966 | 173,076 | 257,966 | 173,076 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,531 | 10,641 | 95,531 | 10,641 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,310,735 | 26,225,845 | 526.20 | 524.51 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,603,162 | 52,518,272 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,310,728 | 26,225,838 | 526.20 | 524.51 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,603,155 | 52,518,265 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,310,757 | 26,225,867 | 526.20 | 524.51 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,603,184 | 52,518,294 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,155 | 11,265 | 96,155 | 11,265 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,539 | 188,649 | 8,548.09 | 5,895.28 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,702,427 | 51,617,537 | 517.02 | 516.18 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,308 | 27,418 | 3,509.62 | 856.81 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,484 | 177,594 | 8,202.62 | 5,549.81 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,772 | 172,882 | 257,772 | 172,882 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,487 | 172,597 | 257,487 | 172,597 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,603,149 | 50,518,259 | 506.03 | 505.18 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,940 | 188,050 | 8,529.38 | 5,876.56 |
| deque | retained | 100,000 | len | 1 / call | 1 | 95,324 | 10,434 | 95,324 | 10,434 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,550 | 551,079 | 19,892.19 | 17,221.22 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,594 | 173,123 | 258,594 | 173,123 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,993 | 321,522 | 12,718.53 | 10,047.56 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 178,895 | 93,424 | 178,895 | 93,424 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,897,456 | 525,171,318 | 5,418.97 | 5,251.71 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 638,189 | 552,718 | 19,943.41 | 17,272.44 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 338,155 | 252,684 | 338,155 | 252,684 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,575 | 487,104 | 17,892.97 | 15,222 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,616 | 93,145 | 178,616 | 93,145 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,677 | 177,787 | 8,208.66 | 5,555.84 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,044 | 94,154 | 22,380.50 | 11,769.25 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 354,786 | 269,315 | 1,385.88 | 1,052.01 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,829 | 186,358 | 8,494.66 | 5,823.69 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,452 | 92,981 | 178,452 | 92,981 |
| deque | stable | 100 | back | 1 / entry | 1 | 177,469 | 92,357 | 177,469 | 92,357 |
| deque | stable | 100 | front | 1 / entry | 1 | 177,443 | 92,331 | 177,443 | 92,331 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,365 | 166,139 | 7,855.16 | 5,191.84 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 177,890 | 92,778 | 177,890 | 92,778 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 96,251 | 11,139 | 96,251 | 11,139 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 96,028 | 10,916 | 96,028 | 10,916 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 208,997 | 123,885 | 4,097.98 | 2,429.12 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 238,934 | 153,822 | 2,389.34 | 1,538.22 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,990 | 123,878 | 4,097.84 | 2,428.98 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,927 | 153,815 | 2,389.27 | 1,538.15 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 209,015 | 123,894 | 4,098.33 | 2,429.29 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,952 | 153,831 | 2,389.52 | 1,538.31 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 177,012 | 91,786 | 177,012 | 91,786 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,824 | 111,598 | 6,150.75 | 3,487.44 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 237,524 | 152,298 | 2,375.24 | 1,522.98 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,405 | 111,179 | 6,137.66 | 3,474.34 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,800 | 99,580 | 5,775 | 3,111.88 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 177,592 | 92,480 | 177,592 | 92,480 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 177,532 | 92,306 | 177,532 | 92,306 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,921 | 151,809 | 2,369.21 | 1,518.09 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,225 | 110,999 | 6,132.03 | 3,468.72 |
| deque | stable | 100 | len | 1 / call | 1 | 96,035 | 10,923 | 96,035 | 10,923 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,895 | 389,088 | 14,840.47 | 12,159 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,503 | 173,810 | 259,503 | 173,810 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,853 | 395,046 | 15,026.66 | 12,345.19 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 339,720 | 254,027 | 339,720 | 254,027 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,131 | 689,579 | 7,751.31 | 6,895.79 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,636 | 385,829 | 14,738.62 | 12,057.16 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 338,876 | 253,183 | 338,876 | 253,183 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,139 | 397,332 | 15,098.09 | 12,416.62 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,244 | 253,551 | 339,244 | 253,551 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,993 | 99,773 | 5,781.03 | 3,117.91 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,832 | 94,619 | 22,479 | 11,827.38 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,729 | 288,036 | 3,737.29 | 2,880.36 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,211 | 262,518 | 10,881.59 | 8,203.69 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,173 | 253,480 | 339,173 | 253,480 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 177,703 | 92,477 | 177,703 | 92,477 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 177,677 | 92,451 | 177,677 | 92,451 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 343,822 | 258,596 | 10,744.44 | 8,081.12 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,389 | 93,163 | 178,389 | 93,163 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,476 | 11,250 | 96,476 | 11,250 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 96,262 | 11,036 | 96,262 | 11,036 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,329,842 | 3,244,616 | 665.84 | 648.79 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,400,729 | 6,315,503 | 640.07 | 631.55 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,329,835 | 3,244,609 | 665.83 | 648.79 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,400,722 | 6,315,496 | 640.07 | 631.55 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,329,639 | 3,244,527 | 665.79 | 648.78 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,400,526 | 6,315,414 | 640.05 | 631.54 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 177,012 | 91,786 | 177,012 | 91,786 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 277,098 | 191,872 | 8,659.31 | 5,996 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,309,994 | 6,224,768 | 631.00 | 622.48 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,405 | 111,179 | 6,137.66 | 3,474.34 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,512 | 179,286 | 8,266 | 5,602.69 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 178,091 | 92,865 | 178,091 | 92,865 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,806 | 92,580 | 177,806 | 92,580 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,200,716 | 6,115,490 | 620.07 | 611.55 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,499 | 191,273 | 8,640.59 | 5,977.28 |
| deque | stable | 10,000 | len | 1 / call | 1 | 96,269 | 11,043 | 96,269 | 11,043 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 637,288 | 551,481 | 19,915.25 | 17,233.78 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,737 | 173,930 | 259,737 | 173,930 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 484,520 | 398,713 | 15,141.25 | 12,459.78 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 339,945 | 254,138 | 339,945 | 254,138 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,279,097 | 49,565,387 | 5,127.91 | 4,956.54 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 631,926 | 546,119 | 19,747.69 | 17,066.22 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 507,670 | 421,977 | 507,670 | 421,977 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 643,429 | 557,622 | 20,107.16 | 17,425.69 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,244 | 253,551 | 339,244 | 253,551 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,705 | 179,479 | 8,272.03 | 5,608.72 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,947 | 94,835 | 22,493.38 | 11,854.38 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 424,270 | 338,463 | 1,657.30 | 1,322.12 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 350,917 | 265,110 | 10,966.16 | 8,284.69 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,398 | 253,591 | 339,398 | 253,591 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 177,703 | 92,477 | 177,703 | 92,477 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 177,677 | 92,451 | 177,677 | 92,451 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,042 | 826,816 | 28,501.31 | 25,838 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,663 | 173,437 | 258,663 | 173,437 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,476 | 11,250 | 96,476 | 11,250 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 96,262 | 11,036 | 96,262 | 11,036 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,454,152 | 31,368,926 | 629.07 | 627.37 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,729,019 | 62,643,793 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,454,145 | 31,368,919 | 629.07 | 627.37 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,729,012 | 62,643,786 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,453,949 | 31,368,837 | 629.07 | 627.36 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,728,816 | 62,643,704 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 177,012 | 91,786 | 177,012 | 91,786 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,372 | 192,146 | 8,667.88 | 6,004.56 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,828,284 | 61,743,058 | 618.28 | 617.43 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,405 | 111,179 | 6,137.66 | 3,474.34 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,282 | 179,056 | 8,258.81 | 5,595.50 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,365 | 173,139 | 258,365 | 173,139 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 258,080 | 172,854 | 258,080 | 172,854 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,729,006 | 60,643,780 | 607.29 | 606.44 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,773 | 191,547 | 8,649.16 | 5,985.84 |
| deque | stable | 100,000 | len | 1 / call | 1 | 96,269 | 11,043 | 96,269 | 11,043 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 717,622 | 631,815 | 22,425.69 | 19,744.22 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,737 | 173,930 | 259,737 | 173,930 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,854 | 479,047 | 17,651.69 | 14,970.22 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 339,945 | 254,138 | 339,945 | 254,138 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 551,002,620 | 534,206,766 | 5,510.03 | 5,342.07 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,238 | 546,431 | 19,757.44 | 17,075.97 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 418,876 | 333,183 | 418,876 | 333,183 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,741 | 557,934 | 20,116.91 | 17,435.44 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,244 | 253,551 | 339,244 | 253,551 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,475 | 179,249 | 8,264.84 | 5,601.53 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,947 | 94,835 | 22,493.38 | 11,854.38 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 506,942 | 421,135 | 1,980.24 | 1,645.06 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,251 | 345,444 | 13,476.59 | 10,795.12 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,398 | 253,591 | 339,398 | 253,591 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 110,334 | 25,060 | 110,334 | 25,060 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 383,001 | 297,727 | 383,001 | 297,727 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 383,053 | 297,779 | 383,053 | 297,779 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 122,342 | 37,068 | 122,342 | 37,068 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 701,673 | 615,573 | 7,016.73 | 6,155.73 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 348,676 | 262,576 | 10,896.12 | 8,205.50 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,935 | 14,661 | 99,935 | 14,661 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 99,087 | 13,813 | 99,087 | 13,813 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 344,557 | 259,283 | 3,445.57 | 2,592.83 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 383,655 | 298,381 | 3,836.55 | 2,983.81 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,145 | 103,371 | 189,145 | 103,371 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,166 | 16,392 | 102,166 | 16,392 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 639,856 | 554,227 | 19,995.50 | 17,319.59 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 123,548 | 38,274 | 123,548 | 38,274 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 382,378 | 297,104 | 382,378 | 297,104 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 391,920 | 306,646 | 3,919.20 | 3,066.46 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 384,674 | 299,400 | 3,846.74 | 2,994 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 203,504 | 118,261 | 6,359.50 | 3,695.66 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 100,066 | 14,792 | 100,066 | 14,792 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 101,099 | 15,825 | 101,099 | 15,825 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 99,699 | 14,425 | 99,699 | 14,425 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 178,992 | 93,749 | 5,593.50 | 2,929.66 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 99,132 | 13,858 | 99,132 | 13,858 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 187,894 | 102,120 | 187,894 | 102,120 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 743,322 | 657,579 | 23,228.81 | 20,549.34 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,186 | 112,412 | 198,186 | 112,412 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,047 | 113,273 | 199,047 | 113,273 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,265 | 10,375 | 95,265 | 10,375 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 384,447 | 299,173 | 3,844.47 | 2,991.73 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 219,435 | 134,062 | 6,857.34 | 4,189.44 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 345,267 | 259,993 | 3,452.67 | 2,599.93 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 344,379 | 259,105 | 3,443.79 | 2,591.05 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,272 | 10,382 | 95,272 | 10,382 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,203 | 159,928 | 247,203 | 159,928 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,083,041 | 1,996,850 | 20,830.41 | 19,968.50 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,180 | 101,406 | 187,180 | 101,406 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 197,472 | 111,698 | 197,472 | 111,698 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,042 | 105,268 | 191,042 | 105,268 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,029 | 16,255 | 102,029 | 16,255 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 189,155 | 103,381 | 189,155 | 103,381 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,200 | 16,426 | 102,200 | 16,426 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,261 | 102,487 | 188,261 | 102,487 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 198,177 | 112,403 | 198,177 | 112,403 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,379 | 105,605 | 191,379 | 105,605 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 101,985 | 16,211 | 101,985 | 16,211 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 639,632 | 554,003 | 19,988.50 | 17,312.59 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 384,250 | 298,976 | 3,842.50 | 2,989.76 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 344,049 | 258,775 | 3,440.49 | 2,587.75 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 188,781 | 103,007 | 188,781 | 103,007 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 198,682 | 112,908 | 198,682 | 112,908 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 384,065 | 298,791 | 3,840.65 | 2,987.91 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 383,040 | 297,766 | 3,830.40 | 2,977.66 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 525,398 | 440,124 | 525,398 | 440,124 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 35,868,913 | 35,783,639 | 35,868,913 | 35,783,639 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 35,878,865 | 35,793,591 | 35,878,865 | 35,793,591 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 23,327,649 | 23,242,375 | 23,327,649 | 23,242,375 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 129,455,077 | 128,594,077 | 12,945.51 | 12,859.41 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,311,710 | 3,225,610 | 103,490.94 | 100,800.31 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 340,723 | 255,449 | 340,723 | 255,449 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 260,085 | 174,811 | 260,085 | 174,811 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 32,207,570 | 32,122,296 | 3,220.76 | 3,212.23 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 36,117,568 | 36,032,294 | 3,611.76 | 3,603.23 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 511,758 | 425,984 | 511,758 | 425,984 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 265,896 | 180,122 | 265,896 | 180,122 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,194,865 | 4,108,733 | 131,089.53 | 128,397.91 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 23,322,671 | 23,237,397 | 23,322,671 | 23,237,397 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 35,868,170 | 35,782,896 | 35,868,170 | 35,782,896 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 36,828,112 | 36,742,838 | 3,682.81 | 3,674.28 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 36,098,166 | 36,012,892 | 3,609.82 | 3,601.29 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,632,825 | 2,547,696 | 82,275.78 | 79,615.50 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,854 | 255,580 | 340,854 | 255,580 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 341,789 | 256,515 | 341,789 | 256,515 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 260,710 | 175,436 | 260,710 | 175,436 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,884,605 | 1,799,476 | 58,893.91 | 56,233.62 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 260,130 | 174,856 | 260,130 | 174,856 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 510,507 | 424,733 | 510,507 | 424,733 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,616,371 | 4,530,385 | 144,261.59 | 141,574.53 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,691 | 515,917 | 601,691 | 515,917 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,978 | 516,204 | 601,978 | 516,204 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,385 | 10,495 | 95,385 | 10,495 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 36,157,339 | 36,072,065 | 3,615.73 | 3,607.21 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,683,991 | 1,598,862 | 52,624.72 | 49,964.44 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 32,207,659 | 32,122,385 | 3,220.77 | 3,212.24 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 32,157,892 | 32,072,618 | 3,215.79 | 3,207.26 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 95,392 | 10,502 | 95,392 | 10,502 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 732,705 | 645,430 | 732,705 | 645,430 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 292,442,196 | 290,717,643 | 29,244.22 | 29,071.76 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 509,793 | 424,019 | 509,793 | 424,019 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 600,977 | 515,203 | 600,977 | 515,203 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 692,602 | 606,502 | 692,602 | 606,502 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,759 | 179,985 | 265,759 | 179,985 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 511,768 | 425,994 | 511,768 | 425,994 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 265,930 | 180,156 | 265,930 | 180,156 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 510,874 | 425,100 | 510,874 | 425,100 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 601,682 | 515,908 | 601,682 | 515,908 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 692,939 | 606,839 | 692,939 | 606,839 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,715 | 179,941 | 265,715 | 179,941 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,193,395 | 4,107,295 | 131,043.59 | 128,352.97 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 36,137,342 | 36,052,068 | 3,613.73 | 3,605.21 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 32,157,562 | 32,072,288 | 3,215.76 | 3,207.23 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 511,394 | 425,620 | 511,394 | 425,620 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 602,187 | 516,413 | 602,187 | 516,413 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 36,117,357 | 36,032,083 | 3,611.74 | 3,603.21 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 36,057,553 | 35,972,279 | 3,605.76 | 3,597.23 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 440,466 | 355,192 | 440,466 | 355,192 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,524,198 | 392,438,924 | 392,524,198 | 392,438,924 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,624,150 | 392,538,876 | 392,624,150 | 392,538,876 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,157,748 | 125,072,474 | 125,157,748 | 125,072,474 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,792,984,846 | 6,784,547,046 | 67,929.85 | 67,845.47 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,404,516 | 5,318,416 | 168,891.12 | 166,200.50 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 421,222 | 335,948 | 421,222 | 335,948 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 340,500 | 255,226 | 340,500 | 255,226 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 355,923,150 | 355,837,876 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,023,148 | 394,937,874 | 3,950.23 | 3,949.38 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,316 | 508,542 | 594,316 | 508,542 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,561 | 261,787 | 347,561 | 261,787 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,493,797 | 8,407,665 | 265,431.16 | 262,739.53 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 125,133,799 | 125,048,525 | 125,133,799 | 125,048,525 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 392,523,455 | 392,438,181 | 392,523,455 | 392,438,181 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 402,123,397 | 402,038,123 | 4,021.23 | 4,020.38 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 394,823,451 | 394,738,177 | 3,948.23 | 3,947.38 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,648,415 | 6,563,286 | 207,762.97 | 205,102.69 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,353 | 336,079 | 421,353 | 336,079 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 422,288 | 337,014 | 422,288 | 337,014 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 341,125 | 255,851 | 341,125 | 255,851 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,137,440 | 4,052,311 | 129,295 | 126,634.72 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,545 | 255,271 | 340,545 | 255,271 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,065 | 507,291 | 593,065 | 507,291 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,559,218 | 7,473,232 | 236,225.56 | 233,538.50 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,843 | 598,069 | 683,843 | 598,069 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 833,020 | 746,788 | 833,020 | 746,788 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,385 | 10,495 | 95,385 | 10,495 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,422,624 | 395,337,350 | 3,954.23 | 3,953.37 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,732,152 | 2,646,758 | 85,379.75 | 82,711.19 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 355,922,944 | 355,837,670 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,423,472 | 355,338,198 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,392 | 10,502 | 95,392 | 10,502 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,068 | 479,793 | 567,068 | 479,793 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,323,406,671 | 6,306,503,952 | 63,234.07 | 63,065.04 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 592,351 | 506,577 | 592,351 | 506,577 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 683,129 | 597,355 | 683,129 | 597,355 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,878 | 591,104 | 676,878 | 591,104 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,424 | 261,650 | 347,424 | 261,650 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 594,326 | 508,552 | 594,326 | 508,552 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,595 | 261,821 | 347,595 | 261,821 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,432 | 507,658 | 593,432 | 507,658 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 683,834 | 598,060 | 683,834 | 598,060 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 677,215 | 591,441 | 677,215 | 591,441 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,380 | 261,606 | 347,380 | 261,606 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,496,390 | 8,410,290 | 265,512.19 | 262,821.56 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,222,627 | 395,137,353 | 3,952.23 | 3,951.37 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,423,142 | 355,337,868 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 593,952 | 508,178 | 593,952 | 508,178 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,341 | 598,567 | 684,341 | 598,567 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,022,642 | 394,937,368 | 3,950.23 | 3,949.37 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,423,133 | 394,337,859 | 3,944.23 | 3,943.38 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 194,348 | 108,738 | 194,348 | 108,738 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 529,768 | 444,158 | 529,768 | 444,158 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 529,820 | 444,210 | 529,820 | 444,210 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 209,206 | 123,596 | 209,206 | 123,596 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 853,007 | 766,571 | 8,530.07 | 7,665.71 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 508,159 | 421,723 | 15,879.97 | 13,178.84 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 183,494 | 97,998 | 183,494 | 97,998 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 182,510 | 97,014 | 182,510 | 97,014 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 480,895 | 395,285 | 4,808.95 | 3,952.85 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 530,393 | 444,783 | 5,303.93 | 4,447.83 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,089 | 266,979 | 353,089 | 266,979 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,963 | 99,853 | 185,963 | 99,853 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 832,731 | 746,766 | 26,022.84 | 23,336.44 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 210,412 | 124,802 | 210,412 | 124,802 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 529,145 | 443,535 | 529,145 | 443,535 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 538,687 | 453,077 | 5,386.87 | 4,530.77 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 531,441 | 445,831 | 5,314.41 | 4,458.31 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 335,260 | 249,681 | 10,476.88 | 7,802.53 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 183,862 | 98,252 | 183,862 | 98,252 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 184,679 | 99,183 | 184,679 | 99,183 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 183,135 | 97,639 | 183,135 | 97,639 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 291,074 | 205,495 | 9,096.06 | 6,421.72 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 182,784 | 97,174 | 182,784 | 97,174 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,734 | 265,624 | 351,734 | 265,624 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 909,513 | 823,434 | 28,422.28 | 25,732.31 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 360,902 | 274,792 | 360,902 | 274,792 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,814 | 275,704 | 361,814 | 275,704 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,249 | 11,023 | 96,249 | 11,023 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 531,214 | 445,604 | 5,312.14 | 4,456.04 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 322,749 | 237,030 | 10,085.91 | 7,407.19 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 481,634 | 396,024 | 4,816.34 | 3,960.24 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 480,717 | 395,107 | 4,807.17 | 3,951.07 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,256 | 11,030 | 96,256 | 11,030 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 399,603 | 311,992 | 399,603 | 311,992 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,107,157 | 2,020,636 | 21,071.57 | 20,206.36 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 351,020 | 264,910 | 351,020 | 264,910 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 360,188 | 274,078 | 360,188 | 274,078 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,396 | 268,286 | 354,396 | 268,286 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,826 | 99,716 | 185,826 | 99,716 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,099 | 266,989 | 353,099 | 266,989 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,997 | 99,887 | 185,997 | 99,887 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,205 | 266,095 | 352,205 | 266,095 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 360,893 | 274,783 | 360,893 | 274,783 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,837 | 268,727 | 354,837 | 268,727 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,782 | 99,672 | 185,782 | 99,672 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 832,456 | 746,491 | 26,014.25 | 23,327.84 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 531,017 | 445,407 | 5,310.17 | 4,454.07 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 480,387 | 394,777 | 4,803.87 | 3,947.77 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,725 | 266,615 | 352,725 | 266,615 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,398 | 275,288 | 361,398 | 275,288 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 530,832 | 445,222 | 5,308.32 | 4,452.22 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 529,778 | 444,168 | 5,297.78 | 4,441.68 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 450,997 | 365,501 | 450,997 | 365,501 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 44,211,271 | 44,125,775 | 44,211,271 | 44,125,775 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 44,221,223 | 44,135,727 | 44,221,223 | 44,135,727 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 28,517,703 | 28,432,207 | 28,517,703 | 28,432,207 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 130,199,254 | 129,335,929 | 13,019.93 | 12,933.59 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 3,783,155 | 3,696,822 | 118,223.59 | 115,525.69 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 185,538 | 99,897 | 185,538 | 99,897 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 184,764 | 99,123 | 184,764 | 99,123 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 39,512,534 | 39,426,924 | 3,951.25 | 3,942.69 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 44,462,532 | 44,376,922 | 4,446.25 | 4,437.69 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 436,228 | 350,232 | 436,228 | 350,232 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 190,444 | 104,448 | 190,444 | 104,448 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,495,663 | 4,409,185 | 140,489.47 | 137,787.03 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 28,512,734 | 28,427,238 | 28,512,734 | 28,427,238 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 44,210,762 | 44,125,152 | 44,210,762 | 44,125,152 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 45,170,704 | 45,085,094 | 4,517.07 | 4,508.51 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 44,440,758 | 44,355,148 | 4,444.08 | 4,435.51 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 796,491 | 711,016 | 24,890.34 | 22,219.25 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,401 | 99,905 | 185,401 | 99,905 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 186,612 | 100,971 | 186,612 | 100,971 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 185,389 | 99,748 | 185,389 | 99,748 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 667,133 | 581,658 | 20,847.91 | 18,176.81 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,533 | 99,037 | 184,533 | 99,037 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 434,873 | 348,877 | 434,873 | 348,877 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,333,627 | 4,247,263 | 135,425.84 | 132,726.97 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,933 | 518,937 | 604,933 | 518,937 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 605,445 | 519,449 | 605,445 | 519,449 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,369 | 11,143 | 96,369 | 11,143 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 44,499,931 | 44,414,321 | 4,449.99 | 4,441.43 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,876,242 | 1,790,491 | 58,632.56 | 55,952.84 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 39,510,251 | 39,424,641 | 3,951.03 | 3,942.46 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 39,462,856 | 39,377,246 | 3,946.29 | 3,937.72 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 96,376 | 11,150 | 96,376 | 11,150 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 399,607 | 311,996 | 399,607 | 311,996 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 303,206,582 | 301,474,729 | 30,320.66 | 30,147.47 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 434,384 | 348,274 | 434,384 | 348,274 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 604,444 | 518,334 | 604,444 | 518,334 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 697,875 | 611,542 | 697,875 | 611,542 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,307 | 104,311 | 190,307 | 104,311 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 436,238 | 350,242 | 436,238 | 350,242 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 190,478 | 104,482 | 190,478 | 104,482 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 435,344 | 349,348 | 435,344 | 349,348 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 604,924 | 518,928 | 604,924 | 518,928 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 698,348 | 612,015 | 698,348 | 612,015 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 190,263 | 104,267 | 190,263 | 104,267 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,484,279 | 4,397,946 | 140,133.72 | 137,435.81 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 44,479,934 | 44,394,324 | 4,447.99 | 4,439.43 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 39,462,526 | 39,376,916 | 3,946.25 | 3,937.69 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 435,864 | 349,868 | 435,864 | 349,868 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 605,429 | 519,433 | 605,429 | 519,433 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 44,459,949 | 44,374,339 | 4,445.99 | 4,437.43 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 44,402,517 | 44,316,907 | 4,440.25 | 4,431.69 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 284,705 | 199,209 | 284,705 | 199,209 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 486,317,907 | 486,232,411 | 486,317,907 | 486,232,411 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 486,417,859 | 486,332,363 | 486,417,859 | 486,332,363 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 148,743,621 | 148,658,125 | 148,743,621 | 148,658,125 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,796,050,346 | 6,787,589,717 | 67,960.50 | 67,875.90 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,717,323 | 5,630,990 | 178,666.34 | 175,968.44 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 186,525 | 100,884 | 186,525 | 100,884 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,667 | 100,026 | 185,667 | 100,026 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 439,349,724 | 439,264,114 | 4,393.50 | 4,392.64 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 488,849,722 | 488,764,112 | 4,888.50 | 4,887.64 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,087,657 | 6,001,179 | 190,239.28 | 187,536.84 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 148,719,681 | 148,634,185 | 148,719,681 | 148,634,185 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 486,317,398 | 486,231,788 | 486,317,398 | 486,231,788 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 495,917,340 | 495,831,730 | 4,959.17 | 4,958.32 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 488,617,394 | 488,531,784 | 4,886.17 | 4,885.32 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 907,697 | 822,222 | 28,365.53 | 25,694.44 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,388 | 100,892 | 186,388 | 100,892 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 187,599 | 101,958 | 187,599 | 101,958 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 186,292 | 100,651 | 186,292 | 100,651 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 693,144 | 607,669 | 21,660.75 | 18,989.66 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,436 | 99,940 | 185,436 | 99,940 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 438,140 | 352,144 | 438,140 | 352,144 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,731,721 | 6,645,357 | 210,366.28 | 207,667.41 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,798 | 681,802 | 767,798 | 681,802 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,677 | 983,212 | 1,069,677 | 983,212 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,369 | 11,143 | 96,369 | 11,143 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 489,216,567 | 489,130,957 | 4,892.17 | 4,891.31 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,684,890 | 2,599,274 | 83,902.81 | 81,227.31 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 439,316,887 | 439,231,277 | 4,393.17 | 4,392.31 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 438,850,046 | 438,764,436 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,376 | 11,150 | 96,376 | 11,150 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 399,607 | 311,996 | 399,607 | 311,996 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,463,268,029 | 6,446,294,716 | 64,632.68 | 64,462.95 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,651 | 351,541 | 437,651 | 351,541 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 767,309 | 681,199 | 767,309 | 681,199 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,147 | 595,151 | 681,147 | 595,151 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,460 | 106,464 | 192,460 | 106,464 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,505 | 353,509 | 439,505 | 353,509 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,631 | 106,635 | 192,631 | 106,635 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,611 | 352,615 | 438,611 | 352,615 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 767,789 | 681,793 | 767,789 | 681,793 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,588 | 595,592 | 681,588 | 595,592 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,416 | 106,420 | 192,416 | 106,420 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,081,908 | 5,995,575 | 190,059.62 | 187,361.72 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 489,016,570 | 488,930,960 | 4,890.17 | 4,889.31 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 438,849,716 | 438,764,106 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,131 | 353,135 | 439,131 | 353,135 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,296 | 682,300 | 768,296 | 682,300 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 488,816,585 | 488,730,975 | 4,888.17 | 4,887.31 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 488,249,707 | 488,164,097 | 4,882.50 | 4,881.64 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 109,748 | 24,474 | 109,748 | 24,474 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 321,661 | 236,387 | 321,661 | 236,387 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 321,703 | 236,429 | 321,703 | 236,429 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 119,293 | 34,019 | 119,293 | 34,019 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 689,323 | 603,223 | 6,893.23 | 6,032.23 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 344,758 | 258,658 | 10,773.69 | 8,083.06 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 195,692 | 110,449 | 6,115.38 | 3,451.53 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,837 | 14,563 | 99,837 | 14,563 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 177,708 | 92,465 | 5,553.38 | 2,889.53 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 99,107 | 13,833 | 99,107 | 13,833 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 551,099 | 465,470 | 17,221.84 | 14,545.94 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 119,298 | 34,024 | 119,298 | 34,024 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 321,711 | 236,437 | 321,711 | 236,437 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 320,972 | 235,698 | 3,209.72 | 2,356.98 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 321,855 | 236,581 | 3,218.55 | 2,365.81 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,917 | 14,643 | 99,917 | 14,643 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 99,116 | 13,842 | 99,116 | 13,842 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,971 | 17,197 | 102,971 | 17,197 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 724,072 | 638,329 | 22,627.25 | 19,947.78 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 197,603 | 111,829 | 197,603 | 111,829 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,462 | 112,688 | 198,462 | 112,688 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 321,780 | 236,506 | 3,217.80 | 2,365.06 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 181,986 | 96,733 | 5,687.06 | 3,022.91 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,276 | 10,386 | 95,276 | 10,386 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 247,227 | 159,952 | 247,227 | 159,952 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,027,769 | 1,941,555 | 20,277.69 | 19,415.55 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,940 | 105,166 | 190,940 | 105,166 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,046 | 16,272 | 102,046 | 16,272 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 193,936 | 108,162 | 193,936 | 108,162 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,412 | 12,638 | 98,412 | 12,638 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 551,029 | 465,400 | 17,219.66 | 14,543.75 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 320,790 | 235,516 | 3,207.90 | 2,355.16 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 523,640 | 438,366 | 523,640 | 438,366 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 29,738,911 | 29,653,637 | 29,738,911 | 29,653,637 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 29,748,853 | 29,663,579 | 29,748,853 | 29,663,579 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 19,539,369 | 19,454,095 | 19,539,369 | 19,454,095 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 128,215,577 | 127,354,577 | 12,821.56 | 12,735.46 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,307,792 | 3,221,692 | 103,368.50 | 100,677.88 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,625,013 | 2,539,884 | 82,031.66 | 79,371.38 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 340,625 | 255,351 | 340,625 | 255,351 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,883,321 | 1,798,192 | 58,853.78 | 56,193.50 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 260,105 | 174,831 | 260,105 | 174,831 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,706,269 | 3,620,137 | 115,820.91 | 113,129.28 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 19,539,374 | 19,454,100 | 19,539,374 | 19,454,100 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 29,748,861 | 29,663,587 | 29,748,861 | 29,663,587 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 29,738,102 | 29,652,828 | 2,973.81 | 2,965.28 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 29,818,185 | 29,732,911 | 2,981.82 | 2,973.29 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,705 | 255,431 | 340,705 | 255,431 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 260,114 | 174,840 | 260,114 | 174,840 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 345,976 | 260,202 | 345,976 | 260,202 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,596,802 | 4,510,816 | 143,650.06 | 140,963 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,108 | 515,334 | 601,108 | 515,334 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,397 | 515,623 | 601,397 | 515,623 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 95,387 | 10,497 | 95,387 | 10,497 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 29,887,410 | 29,802,136 | 2,988.74 | 2,980.21 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,644,909 | 1,559,635 | 51,403.41 | 48,738.59 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 95,396 | 10,506 | 95,396 | 10,506 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 732,729 | 645,454 | 732,729 | 645,454 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 286,912,169 | 285,189,253 | 28,691.22 | 28,518.93 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 692,526 | 606,426 | 692,526 | 606,426 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,776 | 180,002 | 265,776 | 180,002 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 696,316 | 610,216 | 696,316 | 610,216 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,416 | 173,642 | 259,416 | 173,642 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,704,889 | 3,618,789 | 115,777.78 | 113,087.16 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 29,787,420 | 29,702,146 | 2,978.74 | 2,970.21 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 439,958 | 354,684 | 439,958 | 354,684 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 331,225,752 | 331,140,478 | 331,225,752 | 331,140,478 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 331,325,694 | 331,240,420 | 331,325,694 | 331,240,420 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 109,740,647 | 109,655,373 | 109,740,647 | 109,655,373 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,780,589,746 | 6,772,151,946 | 67,805.90 | 67,721.52 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,400,598 | 5,314,498 | 168,768.69 | 166,078.06 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,640,603 | 6,555,474 | 207,518.84 | 204,858.56 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 421,124 | 335,850 | 421,124 | 335,850 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,136,156 | 4,051,027 | 129,254.88 | 126,594.59 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 340,520 | 255,246 | 340,520 | 255,246 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,286,387 | 7,200,255 | 227,699.59 | 225,007.97 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 109,740,652 | 109,655,378 | 109,740,652 | 109,655,378 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 331,325,702 | 331,240,428 | 331,325,702 | 331,240,428 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 331,224,943 | 331,139,669 | 3,312.25 | 3,311.40 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 332,025,026 | 331,939,752 | 3,320.25 | 3,319.40 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,204 | 335,930 | 421,204 | 335,930 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,529 | 255,255 | 340,529 | 255,255 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 428,142 | 342,368 | 428,142 | 342,368 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,539,038 | 7,453,052 | 235,594.94 | 232,907.88 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,262 | 597,488 | 683,262 | 597,488 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 832,430 | 746,198 | 832,430 | 746,198 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,387 | 10,497 | 95,387 | 10,497 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 332,724,251 | 332,638,977 | 3,327.24 | 3,326.39 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,693,278 | 2,608,004 | 84,164.94 | 81,500.12 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,396 | 10,506 | 95,396 | 10,506 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 567,092 | 479,817 | 567,092 | 479,817 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,268,585,668 | 6,251,701,081 | 62,685.86 | 62,517.01 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,776 | 591,002 | 676,776 | 591,002 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,441 | 261,667 | 347,441 | 261,667 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 681,068 | 595,294 | 681,068 | 595,294 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 339,834 | 254,060 | 339,834 | 254,060 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,287,502 | 7,201,402 | 227,734.44 | 225,043.81 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 331,724,261 | 331,638,987 | 3,317.24 | 3,316.39 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 193,658 | 108,048 | 193,658 | 108,048 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 458,028 | 372,418 | 458,028 | 372,418 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 458,070 | 372,460 | 458,070 | 372,460 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 205,637 | 120,027 | 205,637 | 120,027 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 840,668 | 754,232 | 8,406.68 | 7,542.32 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 504,252 | 417,816 | 15,757.88 | 13,056.75 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 327,440 | 241,861 | 10,232.50 | 7,558.16 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 183,625 | 98,015 | 183,625 | 98,015 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 289,790 | 204,211 | 9,055.94 | 6,381.59 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 182,759 | 97,149 | 182,759 | 97,149 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 745,451 | 659,486 | 23,295.34 | 20,608.94 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 205,642 | 120,032 | 205,642 | 120,032 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 458,078 | 372,468 | 458,078 | 372,468 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 457,339 | 371,729 | 4,573.39 | 3,717.29 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 458,222 | 372,612 | 4,582.22 | 3,726.12 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 183,705 | 98,095 | 183,705 | 98,095 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 182,768 | 97,158 | 182,768 | 97,158 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,915 | 100,805 | 186,915 | 100,805 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 890,274 | 804,195 | 27,821.06 | 25,131.09 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 360,330 | 274,220 | 360,330 | 274,220 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,240 | 275,130 | 361,240 | 275,130 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,251 | 11,025 | 96,251 | 11,025 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 458,147 | 372,537 | 4,581.47 | 3,725.37 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,294 | 195,565 | 8,790.44 | 6,111.41 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,260 | 11,034 | 96,260 | 11,034 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 399,627 | 312,016 | 399,627 | 312,016 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,065,668 | 1,979,230 | 20,656.68 | 19,792.30 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,305 | 268,195 | 354,305 | 268,195 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,854 | 99,744 | 185,854 | 99,744 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 358,845 | 272,735 | 358,845 | 272,735 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 182,220 | 96,110 | 182,220 | 96,110 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 745,352 | 659,387 | 23,292.25 | 20,605.84 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 457,157 | 371,547 | 4,571.57 | 3,715.47 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 448,927 | 363,431 | 448,927 | 363,431 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 37,041,269 | 36,955,773 | 37,041,269 | 36,955,773 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 37,051,211 | 36,965,715 | 37,051,211 | 36,965,715 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 24,086,703 | 24,001,207 | 24,086,703 | 24,001,207 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 128,959,864 | 128,096,539 | 12,895.99 | 12,809.65 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 3,779,248 | 3,692,915 | 118,101.50 | 115,403.59 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 788,671 | 703,196 | 24,645.97 | 21,974.88 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 185,164 | 99,668 | 185,164 | 99,668 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 665,849 | 580,374 | 20,807.78 | 18,136.69 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 184,508 | 99,012 | 184,508 | 99,012 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,208,566 | 3,122,088 | 100,267.69 | 97,565.25 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 24,086,708 | 24,001,212 | 24,086,708 | 24,001,212 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 37,051,219 | 36,965,723 | 37,051,219 | 36,965,723 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 37,040,694 | 36,955,084 | 3,704.07 | 3,695.51 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 37,120,777 | 37,035,167 | 3,712.08 | 3,703.52 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,244 | 99,748 | 185,244 | 99,748 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,517 | 99,021 | 184,517 | 99,021 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 190,671 | 104,675 | 190,671 | 104,675 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,314,069 | 4,227,705 | 134,814.66 | 132,115.78 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,361 | 518,365 | 604,361 | 518,365 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 604,875 | 518,879 | 604,875 | 518,879 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 96,371 | 11,145 | 96,371 | 11,145 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 37,190,002 | 37,104,392 | 3,719.00 | 3,710.44 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,832,992 | 1,747,527 | 57,281 | 54,610.22 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 399,631 | 312,020 | 399,631 | 312,020 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 297,386,714 | 295,656,697 | 29,738.67 | 29,565.67 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 697,810 | 611,477 | 697,810 | 611,477 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,335 | 104,339 | 190,335 | 104,339 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 704,120 | 617,787 | 704,120 | 617,787 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 183,975 | 97,979 | 183,975 | 97,979 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,200,178 | 3,113,845 | 100,005.56 | 97,307.66 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 37,090,012 | 37,004,402 | 3,709.00 | 3,700.44 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 284,093 | 198,597 | 284,093 | 198,597 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 414,619,461 | 414,533,965 | 414,619,461 | 414,533,965 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 414,719,403 | 414,633,907 | 414,719,403 | 414,633,907 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 130,710,816 | 130,625,320 | 130,710,816 | 130,625,320 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,783,656,324 | 6,775,195,695 | 67,836.56 | 67,751.96 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,713,416 | 5,627,083 | 178,544.25 | 175,846.34 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 899,877 | 814,402 | 28,121.16 | 25,450.06 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 186,151 | 100,655 | 186,151 | 100,655 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 691,860 | 606,385 | 21,620.62 | 18,949.53 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 185,411 | 99,915 | 185,411 | 99,915 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,841,746 | 3,755,268 | 120,054.56 | 117,352.12 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 130,710,821 | 130,625,325 | 130,710,821 | 130,625,325 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 414,719,411 | 414,633,915 | 414,719,411 | 414,633,915 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 414,618,886 | 414,533,276 | 4,146.19 | 4,145.33 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 415,418,969 | 415,333,359 | 4,154.19 | 4,153.33 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,231 | 100,735 | 186,231 | 100,735 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,420 | 99,924 | 185,420 | 99,924 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,325 | 107,329 | 193,325 | 107,329 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,711,552 | 6,625,188 | 209,736 | 207,037.12 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,228 | 681,232 | 767,228 | 681,232 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,098 | 982,633 | 1,069,098 | 982,633 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,371 | 11,145 | 96,371 | 11,145 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 416,118,194 | 416,032,584 | 4,161.18 | 4,160.33 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,641,787 | 2,556,322 | 82,555.84 | 79,885.06 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 399,631 | 312,020 | 399,631 | 312,020 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,401,093,977 | 6,384,139,493 | 64,010.94 | 63,841.39 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,056 | 595,060 | 681,056 | 595,060 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,488 | 106,492 | 192,488 | 106,492 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 848,356 | 762,360 | 848,356 | 762,360 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 184,881 | 98,885 | 184,881 | 98,885 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,837,875 | 3,751,542 | 119,933.59 | 117,235.69 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 415,118,204 | 415,032,594 | 4,151.18 | 4,150.33 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 95,249 | 10,359 | 95,249 | 10,359 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 171,115 | 86,225 | 5,347.34 | 2,694.53 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 97,240 | 12,350 | 97,240 | 12,350 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 95,536 | 10,646 | 95,536 | 10,646 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 95,197 | 10,307 | 95,197 | 10,307 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 123,218 | 38,328 | 2,416.04 | 751.53 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 148,098 | 63,208 | 1,480.98 | 632.08 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,211 | 38,321 | 2,415.90 | 751.39 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 148,091 | 63,201 | 1,480.91 | 632.01 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,233 | 38,343 | 2,416.33 | 751.82 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,113 | 63,223 | 1,481.13 | 632.23 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 96,178 | 11,288 | 96,178 | 11,288 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,806 | 27,916 | 3,525.19 | 872.38 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 146,295 | 61,405 | 1,462.95 | 614.05 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,140 | 27,250 | 3,504.38 | 851.56 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,316 | 17,426 | 3,197.38 | 544.56 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 97,079 | 12,189 | 97,079 | 12,189 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 96,794 | 11,904 | 96,794 | 11,904 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 146,078 | 61,188 | 1,460.78 | 611.88 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,225 | 27,335 | 3,507.03 | 854.22 |
| history-ring | retained | 100 | len | 1 / call | 1 | 95,204 | 10,314 | 95,204 | 10,314 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 95,316 | 10,426 | 95,316 | 10,426 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 95,325 | 10,435 | 95,325 | 10,435 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 587,897 | 502,497 | 5,878.97 | 5,024.97 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 324,045 | 238,517 | 10,126.41 | 7,453.66 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,711 | 93,183 | 178,711 | 93,183 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,490 | 17,600 | 3,202.81 | 550 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,053 | 14,163 | 12,381.62 | 1,770.38 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 95,369 | 10,479 | 95,369 | 10,479 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,231 | 262,341 | 10,850.97 | 8,198.16 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,602 | 92,712 | 177,602 | 92,712 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,536 | 10,646 | 95,536 | 10,646 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,737,640 | 2,652,750 | 547.42 | 530.44 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,377,360 | 5,292,470 | 537.74 | 529.25 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,737,633 | 2,652,743 | 547.42 | 530.44 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,377,353 | 5,292,463 | 537.74 | 529.25 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,737,655 | 2,652,765 | 547.42 | 530.45 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,377,375 | 5,292,485 | 537.74 | 529.25 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,178 | 11,288 | 96,178 | 11,288 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,168 | 108,278 | 6,036.50 | 3,383.69 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,286,457 | 5,201,567 | 528.65 | 520.16 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,140 | 27,250 | 3,504.38 | 851.56 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,591 | 97,701 | 5,705.97 | 3,053.16 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,441 | 92,551 | 177,441 | 92,551 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 177,156 | 92,266 | 177,156 | 92,266 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,177,340 | 5,092,450 | 517.73 | 509.25 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,587 | 107,697 | 6,018.34 | 3,365.53 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 95,324 | 10,434 | 95,324 | 10,434 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 95,316 | 10,426 | 95,316 | 10,426 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 95,325 | 10,435 | 95,325 | 10,435 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,471,733 | 43,763,855 | 4,547.17 | 4,376.39 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 488,313 | 402,785 | 15,259.78 | 12,587.03 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 348,254 | 262,726 | 348,254 | 262,726 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,765 | 97,875 | 5,711.41 | 3,058.59 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,053 | 94,163 | 22,381.62 | 11,770.38 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 95,369 | 10,479 | 95,369 | 10,479 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,398,091 | 1,313,201 | 43,690.34 | 41,037.53 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,964 | 173,074 | 257,964 | 173,074 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,536 | 10,646 | 95,536 | 10,646 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,260,766 | 26,175,876 | 525.20 | 523.51 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,503,194 | 52,418,304 | 525.03 | 524.18 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,260,759 | 26,175,869 | 525.20 | 523.51 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,503,187 | 52,418,297 | 525.03 | 524.18 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,260,781 | 26,175,891 | 525.21 | 523.51 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,503,209 | 52,418,319 | 525.03 | 524.18 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,178 | 11,288 | 96,178 | 11,288 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,530 | 188,640 | 8,547.81 | 5,895 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,602,291 | 51,517,401 | 516.02 | 515.17 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,140 | 27,250 | 3,504.38 | 851.56 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,512 | 177,622 | 8,203.50 | 5,550.69 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,803 | 172,913 | 257,803 | 172,913 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,518 | 172,628 | 257,518 | 172,628 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,503,174 | 50,418,284 | 505.03 | 504.18 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,949 | 188,059 | 8,529.66 | 5,876.84 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 95,324 | 10,434 | 95,324 | 10,434 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 95,316 | 10,426 | 95,316 | 10,426 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 95,325 | 10,435 | 95,325 | 10,435 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 484,808,617 | 468,071,747 | 4,848.09 | 4,680.72 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 647,410 | 561,882 | 20,231.56 | 17,558.81 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,711 | 253,183 | 338,711 | 253,183 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,686 | 177,796 | 8,208.94 | 5,556.12 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,053 | 94,163 | 22,381.62 | 11,770.38 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 96,080 | 10,968 | 96,080 | 10,968 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,673 | 166,447 | 7,864.78 | 5,201.47 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 177,888 | 92,776 | 177,888 | 92,776 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 96,256 | 11,144 | 96,256 | 11,144 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 96,028 | 10,916 | 96,028 | 10,916 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 208,978 | 123,866 | 4,097.61 | 2,428.75 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 238,866 | 153,754 | 2,388.66 | 1,537.54 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,971 | 123,859 | 4,097.47 | 2,428.61 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,859 | 153,747 | 2,388.59 | 1,537.47 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,989 | 123,868 | 4,097.82 | 2,428.78 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,877 | 153,756 | 2,388.77 | 1,537.56 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 177,035 | 91,809 | 177,035 | 91,809 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,815 | 111,589 | 6,150.47 | 3,487.16 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 237,288 | 152,062 | 2,372.88 | 1,520.62 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,237 | 111,011 | 6,132.41 | 3,469.09 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,829 | 99,609 | 5,775.91 | 3,112.78 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 177,623 | 92,511 | 177,623 | 92,511 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 177,563 | 92,337 | 177,563 | 92,337 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,846 | 151,734 | 2,368.46 | 1,517.34 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,234 | 111,008 | 6,132.31 | 3,469 |
| history-ring | stable | 100 | len | 1 / call | 1 | 96,035 | 10,923 | 96,035 | 10,923 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 96,036 | 10,924 | 96,036 | 10,924 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 96,045 | 10,933 | 96,045 | 10,933 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 723,016 | 637,280 | 7,230.16 | 6,372.80 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,474 | 389,610 | 14,858.56 | 12,175.31 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,339 | 253,589 | 339,339 | 253,589 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 177,404 | 92,178 | 177,404 | 92,178 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 185,003 | 99,783 | 5,781.34 | 3,118.22 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,841 | 94,628 | 22,480.12 | 11,828.50 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 96,314 | 11,088 | 96,314 | 11,088 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,130 | 258,904 | 10,754.06 | 8,090.75 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,387 | 93,161 | 178,387 | 93,161 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,481 | 11,255 | 96,481 | 11,255 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 96,262 | 11,036 | 96,262 | 11,036 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,324,873 | 3,239,647 | 664.84 | 647.80 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,390,761 | 6,305,535 | 639.08 | 630.55 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,324,866 | 3,239,640 | 664.84 | 647.80 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,390,754 | 6,305,528 | 639.08 | 630.55 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,324,663 | 3,239,551 | 664.80 | 647.78 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,390,551 | 6,305,439 | 639.06 | 630.54 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 177,035 | 91,809 | 177,035 | 91,809 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 277,089 | 191,863 | 8,659.03 | 5,995.72 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,299,858 | 6,214,632 | 629.99 | 621.46 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,237 | 111,011 | 6,132.41 | 3,469.09 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,541 | 179,315 | 8,266.91 | 5,603.59 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 178,122 | 92,896 | 178,122 | 92,896 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,837 | 92,611 | 177,837 | 92,611 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,190,741 | 6,105,515 | 619.07 | 610.55 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,508 | 191,282 | 8,640.88 | 5,977.56 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 96,269 | 11,043 | 96,269 | 11,043 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 96,261 | 11,035 | 96,261 | 11,035 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 96,270 | 11,044 | 96,270 | 11,044 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,577,855 | 43,862,917 | 4,557.79 | 4,386.29 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 639,015 | 553,151 | 19,969.22 | 17,285.97 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 508,002 | 422,138 | 508,002 | 422,138 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 177,404 | 92,178 | 177,404 | 92,178 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,715 | 179,489 | 8,272.34 | 5,609.03 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,956 | 94,844 | 22,494.50 | 11,855.50 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 96,314 | 11,088 | 96,314 | 11,088 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,350 | 827,124 | 28,510.94 | 25,847.62 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,661 | 173,435 | 258,661 | 173,435 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,481 | 11,255 | 96,481 | 11,255 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 96,262 | 11,036 | 96,262 | 11,036 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,404,183 | 31,318,957 | 628.07 | 626.37 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,629,051 | 62,543,825 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,404,176 | 31,318,950 | 628.07 | 626.37 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,629,044 | 62,543,818 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,403,973 | 31,318,861 | 628.07 | 626.36 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,628,841 | 62,543,729 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 177,035 | 91,809 | 177,035 | 91,809 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,363 | 192,137 | 8,667.59 | 6,004.28 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,728,148 | 61,642,922 | 617.28 | 616.43 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,237 | 111,011 | 6,132.41 | 3,469.09 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,310 | 179,084 | 8,259.69 | 5,596.38 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,396 | 173,170 | 258,396 | 173,170 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 258,111 | 172,885 | 258,111 | 172,885 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,629,031 | 60,543,805 | 606.29 | 605.44 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,782 | 191,556 | 8,649.44 | 5,986.12 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 96,269 | 11,043 | 96,269 | 11,043 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 96,261 | 11,035 | 96,261 | 11,035 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 96,270 | 11,044 | 96,270 | 11,044 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 493,914,212 | 477,107,626 | 4,939.14 | 4,771.08 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 718,019 | 632,155 | 22,438.09 | 19,754.84 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,564 | 413,700 | 499,564 | 413,700 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 177,404 | 92,178 | 177,404 | 92,178 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,484 | 179,258 | 8,265.12 | 5,601.81 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,956 | 94,844 | 22,494.50 | 11,855.50 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 114,864 | 29,590 | 114,864 | 29,590 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 189,382 | 104,108 | 1,893.82 | 1,041.08 |
| map | retained | 100 | any_first | 1 / entries | 1 | 114,893 | 29,619 | 114,893 | 29,619 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 190,303 | 105,029 | 1,903.03 | 1,050.29 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,342,660 | 1,256,886 | 13,426.60 | 12,568.86 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 640,307 | 554,533 | 20,009.59 | 17,329.16 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 140,760 | 55,486 | 5,630.40 | 2,219.44 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 100,593 | 15,319 | 100,593 | 15,319 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 103,644 | 18,370 | 103,644 | 18,370 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,905,658 | 4,817,985 | 49,056.58 | 48,179.85 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,851,627 | 4,765,853 | 48,516.27 | 47,658.53 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 124,924 | 39,650 | 4,996.96 | 1,586 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 134,643 | 49,369 | 5,385.72 | 1,974.76 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 211,977 | 126,203 | 211,977 | 126,203 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 114,947 | 29,173 | 114,947 | 29,173 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,363,869 | 1,278,095 | 42,620.91 | 39,940.47 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,154 | 1,286,380 | 42,879.81 | 40,199.38 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,676,129 | 1,590,355 | 52,379.03 | 49,698.59 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,570,751 | 2,483,078 | 25,707.51 | 24,830.78 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,517,677 | 2,431,903 | 25,176.77 | 24,319.03 |
| map | retained | 100 | find_first | 1 / entries | 1 | 114,883 | 29,609 | 114,883 | 29,609 |
| map | retained | 100 | find_last | 100 / entries | 1 | 190,039 | 104,765 | 1,900.39 | 1,047.65 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 149,952 | 64,678 | 2,940.24 | 1,268.20 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 190,186 | 104,912 | 1,901.86 | 1,049.12 |
| map | retained | 100 | first | 1 / calls | 1 | 115,383 | 30,109 | 115,383 | 30,109 |
| map | retained | 100 | fold | 100 / entries | 1 | 198,210 | 112,936 | 1,982.10 | 1,129.36 |
| map | retained | 100 | for_each | 100 / entries | 1 | 190,370 | 105,096 | 1,903.70 | 1,050.96 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,739,670 | 4,652,010 | 47,396.70 | 46,520.10 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 333,708 | 248,434 | 10,428.38 | 7,763.56 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 101,051 | 15,777 | 101,051 | 15,777 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 100,911 | 15,637 | 100,911 | 15,637 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 103,586 | 18,312 | 103,586 | 18,312 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 103,709 | 18,435 | 103,709 | 18,435 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 207,600 | 121,826 | 207,600 | 121,826 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,140 | 125,366 | 211,140 | 125,366 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 95,442 | 10,552 | 95,442 | 10,552 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 134,810 | 49,536 | 5,392.40 | 1,981.44 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 192,128 | 106,854 | 1,921.28 | 1,068.54 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 134,882 | 49,608 | 4,215.06 | 1,550.25 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 140,671 | 55,397 | 4,395.97 | 1,731.16 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 201,821 | 116,547 | 2,018.21 | 1,165.47 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 144,853 | 59,579 | 4,526.66 | 1,861.84 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 159,375 | 74,101 | 1,593.75 | 741.01 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 122,985 | 37,711 | 3,843.28 | 1,178.47 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 131,364 | 46,090 | 5,254.56 | 1,843.60 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 126,009 | 40,735 | 5,040.36 | 1,629.40 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 167,249 | 81,975 | 1,672.49 | 819.75 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 131,219 | 45,945 | 4,100.59 | 1,435.78 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 125,953 | 40,679 | 5,038.12 | 1,627.16 |
| map | retained | 100 | last | 1 / calls | 1 | 117,723 | 32,449 | 117,723 | 32,449 |
| map | retained | 100 | len | 1 / calls | 1 | 95,440 | 10,550 | 95,440 | 10,550 |
| map | retained | 100 | new | 1 / calls | 1 | 243,920 | 156,658 | 243,920 | 156,658 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,570 | 131,796 | 217,570 | 131,796 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,464 | 124,690 | 210,464 | 124,690 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,734,056 | 4,648,610 | 47,340.56 | 46,486.10 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 206,910 | 121,136 | 206,910 | 121,136 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,450 | 124,676 | 210,450 | 124,676 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 145,724 | 60,450 | 5,828.96 | 2,418 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 139,639 | 54,365 | 5,585.56 | 2,174.60 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 131,616 | 46,342 | 5,264.64 | 1,853.68 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 125,779 | 40,505 | 5,031.16 | 1,620.20 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 144,522 | 59,248 | 5,780.88 | 2,369.92 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 138,680 | 53,406 | 5,547.20 | 2,136.24 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 290,771 | 204,997 | 290,771 | 204,997 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 114,934 | 29,160 | 114,934 | 29,160 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 211,930 | 126,156 | 211,930 | 126,156 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 114,892 | 29,118 | 114,892 | 29,118 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,171,471 | 4,085,697 | 41,714.71 | 40,856.97 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 962,647 | 876,873 | 30,082.72 | 27,402.28 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 128,320 | 43,046 | 4,010 | 1,345.19 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 140,447 | 55,173 | 4,388.97 | 1,724.16 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 127,834 | 42,560 | 3,994.81 | 1,330 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 127,824 | 42,550 | 3,994.50 | 1,329.69 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 139,549 | 54,275 | 4,360.91 | 1,696.09 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 139,416 | 54,142 | 4,356.75 | 1,691.94 |
| map | retained | 100 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 208,030 | 122,256 | 208,030 | 122,256 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,171 | 125,397 | 211,171 | 125,397 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,386 | 205,612 | 291,386 | 205,612 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 114,908 | 29,134 | 114,908 | 29,134 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 291,160 | 205,386 | 291,160 | 205,386 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 114,917 | 29,143 | 114,917 | 29,143 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,675,913 | 1,590,139 | 52,372.28 | 49,691.84 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 290,276 | 205,002 | 2,902.76 | 2,050.02 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 166,526 | 81,252 | 5,203.94 | 2,539.12 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 124,445 | 39,171 | 4,977.80 | 1,566.84 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 134,317 | 49,043 | 5,372.68 | 1,961.72 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 211,981 | 126,207 | 211,981 | 126,207 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,712 | 143,938 | 229,712 | 143,938 |
| map | retained | 100 | values_full | 100 / entries | 1 | 191,194 | 105,920 | 1,911.94 | 1,059.20 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 134,288 | 49,014 | 4,196.50 | 1,531.69 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 134,170 | 48,896 | 5,366.80 | 1,955.84 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 194,205 | 108,931 | 194,205 | 108,931 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,719,497 | 9,634,223 | 971.95 | 963.42 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 194,234 | 108,960 | 194,234 | 108,960 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,809,518 | 9,724,244 | 980.95 | 972.42 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 155,678,740 | 154,821,000 | 15,567.87 | 15,482.10 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 1,174,599 | 1,088,825 | 36,706.22 | 34,025.78 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 633,000 | 547,726 | 19,781.25 | 17,116.44 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 345,227 | 259,953 | 345,227 | 259,953 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 342,774 | 257,500 | 342,774 | 257,500 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 499,329,084 | 499,241,417 | 49,932.91 | 49,924.14 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 517,736,389 | 516,878,649 | 51,773.64 | 51,687.86 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 453,659 | 368,385 | 14,176.84 | 11,512.03 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 626,736 | 541,462 | 19,585.50 | 16,920.69 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 693,198 | 607,424 | 693,198 | 607,424 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 358,841 | 273,067 | 358,841 | 273,067 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 3,434,585 | 3,348,811 | 107,330.78 | 104,650.34 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,151,107 | 2,065,333 | 67,222.09 | 64,541.66 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 2,312,744 | 2,226,970 | 72,273.25 | 69,592.81 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 252,364,196 | 252,276,529 | 25,236.42 | 25,227.65 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 266,006,672 | 265,148,932 | 26,600.67 | 26,514.89 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 194,224 | 108,950 | 194,224 | 108,950 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,799,354 | 9,714,080 | 979.94 | 971.41 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,437,864 | 5,352,590 | 1,087.36 | 1,070.30 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,799,501 | 9,714,227 | 979.95 | 971.42 |
| map | retained | 10,000 | first | 1 / calls | 1 | 194,724 | 109,450 | 194,724 | 109,450 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,619,316 | 10,534,042 | 1,061.93 | 1,053.40 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,888,776 | 9,803,502 | 988.88 | 980.35 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 499,570,147 | 499,482,443 | 49,957.01 | 49,948.24 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,341,779 | 1,256,650 | 41,930.59 | 39,270.31 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 425,676 | 340,402 | 425,676 | 340,402 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 425,542 | 340,268 | 425,542 | 340,268 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 342,713 | 257,439 | 342,713 | 257,439 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 342,830 | 257,556 | 342,830 | 257,556 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 691,050 | 605,276 | 691,050 | 605,276 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 697,889 | 612,115 | 697,889 | 612,115 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,451 | 10,561 | 95,451 | 10,561 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 626,959 | 541,685 | 19,592.47 | 16,927.66 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,009,334 | 9,924,060 | 1,000.93 | 992.41 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 303,993 | 218,719 | 9,499.78 | 6,834.97 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 572,165 | 486,891 | 17,880.16 | 15,215.34 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,393,625 | 10,308,351 | 1,039.36 | 1,030.84 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 568,943 | 483,669 | 17,779.47 | 15,114.66 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,921,624 | 6,836,350 | 692.16 | 683.63 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 290,804 | 205,530 | 9,087.62 | 6,422.81 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 485,248 | 399,974 | 15,164 | 12,499.19 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 454,879 | 369,605 | 14,214.97 | 11,550.16 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,201,606 | 7,116,332 | 720.16 | 711.63 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 396,274 | 311,000 | 12,383.56 | 9,718.75 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 455,005 | 369,731 | 14,218.91 | 11,554.09 |
| map | retained | 10,000 | last | 1 / calls | 1 | 362,791 | 277,517 | 362,791 | 277,517 |
| map | retained | 10,000 | len | 1 / calls | 1 | 95,449 | 10,559 | 95,449 | 10,559 |
| map | retained | 10,000 | new | 1 / calls | 1 | 243,975 | 156,669 | 243,975 | 156,669 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 294,875 | 209,101 | 294,875 | 209,101 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 533,067 | 447,293 | 533,067 | 447,293 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 527,222,787 | 525,483,050 | 52,722.28 | 52,548.31 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 690,360 | 604,586 | 690,360 | 604,586 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 697,199 | 611,425 | 697,199 | 611,425 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 663,428 | 578,154 | 20,732.12 | 18,067.31 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 632,335 | 547,061 | 19,760.47 | 17,095.66 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 485,604 | 400,330 | 15,175.12 | 12,510.31 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 454,780 | 369,506 | 14,211.88 | 11,547.06 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 662,224 | 576,950 | 20,694.50 | 18,029.69 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 631,367 | 546,093 | 19,730.22 | 17,065.41 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,651 | 443,877 | 529,651 | 443,877 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 359,120 | 273,346 | 359,120 | 273,346 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 693,151 | 607,377 | 693,151 | 607,377 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 358,786 | 273,012 | 358,786 | 273,012 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 497,056,785 | 496,199,045 | 49,705.68 | 49,619.90 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,935,836 | 1,850,062 | 60,494.88 | 57,814.44 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 398,026 | 312,752 | 12,438.31 | 9,773.50 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 571,679 | 486,405 | 17,864.97 | 15,200.16 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 397,540 | 312,266 | 12,423.12 | 9,758.31 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 397,530 | 312,256 | 12,422.81 | 9,758 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 571,043 | 485,769 | 17,845.09 | 15,180.28 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 570,648 | 485,374 | 17,832.75 | 15,167.94 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 691,481 | 605,707 | 691,481 | 605,707 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 697,921 | 612,147 | 697,921 | 612,147 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 610,264 | 524,490 | 610,264 | 524,490 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 359,106 | 273,332 | 359,106 | 273,332 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 610,041 | 524,267 | 610,041 | 524,267 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 359,104 | 273,330 | 359,104 | 273,330 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,319,360 | 2,233,586 | 72,480 | 69,799.56 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,789,682 | 19,704,408 | 1,978.97 | 1,970.44 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 335,637 | 250,363 | 10,488.66 | 7,823.84 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 453,151 | 367,877 | 14,160.97 | 11,496.16 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 626,183 | 540,909 | 19,568.22 | 16,903.41 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 693,202 | 607,428 | 693,202 | 607,428 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 720,355 | 634,581 | 720,355 | 634,581 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,958,900 | 9,873,626 | 995.89 | 987.36 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 303,399 | 218,125 | 9,481.22 | 6,816.41 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 626,246 | 540,972 | 19,570.19 | 16,905.38 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 193,035 | 107,761 | 193,035 | 107,761 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,311,805 | 95,226,531 | 953.12 | 952.27 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 193,064 | 107,790 | 193,064 | 107,790 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,211,826 | 96,126,552 | 962.12 | 961.27 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,785,345,173 | 2,776,939,321 | 27,853.45 | 27,769.39 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,943,911 | 1,858,137 | 60,747.22 | 58,066.78 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 798,456 | 713,182 | 24,951.75 | 22,286.94 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 351,270 | 265,996 | 351,270 | 265,996 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 344,354 | 259,080 | 344,354 | 259,080 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,040,566,470 | 5,040,478,803 | 50,405.66 | 50,404.79 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,609,375,381 | 5,600,969,529 | 56,093.75 | 56,009.70 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 538,233 | 452,959 | 16,819.78 | 14,154.97 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 791,434 | 706,160 | 24,732.31 | 22,067.50 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,278 | 622,504 | 708,278 | 622,504 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 355,844 | 270,070 | 355,844 | 270,070 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,085 | 8,977,311 | 283,221.41 | 280,540.97 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,414 | 2,214,640 | 71,887.94 | 69,207.50 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,950,175 | 2,864,401 | 92,192.97 | 89,512.53 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,560,661,653 | 2,560,573,986 | 25,606.62 | 25,605.74 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,089,687,958 | 3,081,282,106 | 30,896.88 | 30,812.82 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 193,054 | 107,780 | 193,054 | 107,780 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,111,662 | 96,026,388 | 961.12 | 960.26 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,515,307 | 52,430,033 | 1,050.29 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,111,809 | 96,026,535 | 961.12 | 960.27 |
| map | retained | 100,000 | first | 1 / calls | 1 | 193,554 | 108,280 | 193,554 | 108,280 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,311,624 | 104,226,350 | 1,043.12 | 1,042.26 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,011,084 | 96,925,810 | 970.11 | 969.26 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,041,535,769 | 5,041,448,065 | 50,415.36 | 50,414.48 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,538,999 | 4,453,870 | 141,843.72 | 139,183.44 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 431,719 | 346,445 | 431,719 | 346,445 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 431,585 | 346,311 | 431,585 | 346,311 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 344,293 | 259,019 | 344,293 | 259,019 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 344,410 | 259,136 | 344,410 | 259,136 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 706,898 | 621,124 | 706,898 | 621,124 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 692,452 | 606,678 | 692,452 | 606,678 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,451 | 10,561 | 95,451 | 10,561 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 791,657 | 706,383 | 24,739.28 | 22,074.47 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,211,642 | 98,126,368 | 982.12 | 981.26 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 373,822 | 288,548 | 11,681.94 | 9,017.12 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,629 | 579,355 | 20,769.66 | 18,104.84 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,893,783 | 101,808,509 | 1,018.94 | 1,018.09 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 587,877 | 502,603 | 18,371.16 | 15,706.34 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,417,564 | 67,332,290 | 674.18 | 673.32 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 282,284 | 197,010 | 8,821.38 | 6,156.56 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 578,678 | 493,404 | 18,083.69 | 15,418.88 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 539,383 | 454,109 | 16,855.72 | 14,190.91 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,012,663 | 69,927,389 | 700.13 | 699.27 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,464 | 409,190 | 15,452 | 12,787.19 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 539,579 | 454,305 | 16,861.84 | 14,197.03 |
| map | retained | 100,000 | last | 1 / calls | 1 | 366,332 | 281,058 | 366,332 | 281,058 |
| map | retained | 100,000 | len | 1 / calls | 1 | 95,449 | 10,559 | 95,449 | 10,559 |
| map | retained | 100,000 | new | 1 / calls | 1 | 243,975 | 156,669 | 243,975 | 156,669 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 290,963 | 205,189 | 290,963 | 205,189 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,691 | 450,917 | 536,691 | 450,917 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,908,004,517 | 6,890,947,409 | 69,080.05 | 68,909.47 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 706,208 | 620,434 | 706,208 | 620,434 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,762 | 605,988 | 691,762 | 605,988 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 836,858 | 751,584 | 26,151.81 | 23,487 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 796,909 | 711,635 | 24,903.41 | 22,238.59 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 579,984 | 494,710 | 18,124.50 | 15,459.69 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 539,284 | 454,010 | 16,852.62 | 14,187.81 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 836,585 | 751,311 | 26,143.28 | 23,478.47 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 795,851 | 710,577 | 24,870.34 | 22,205.53 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 545,115 | 459,341 | 545,115 | 459,341 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 356,123 | 270,349 | 356,123 | 270,349 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 708,231 | 622,457 | 708,231 | 622,457 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 355,789 | 270,015 | 355,789 | 270,015 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,881,143,705 | 5,872,737,853 | 58,811.44 | 58,727.38 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,025,581 | 1,939,807 | 63,299.41 | 60,618.97 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 492,164 | 406,890 | 15,380.12 | 12,715.31 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 665,119 | 579,845 | 20,784.97 | 18,120.16 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,678 | 406,404 | 15,364.94 | 12,700.12 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,668 | 406,394 | 15,364.62 | 12,699.81 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,507 | 578,233 | 20,734.59 | 18,069.78 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 664,088 | 578,814 | 20,752.75 | 18,087.94 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 707,329 | 621,555 | 707,329 | 621,555 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 692,484 | 606,710 | 692,484 | 606,710 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 625,787 | 540,013 | 625,787 | 540,013 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,596 | 270,822 | 356,596 | 270,822 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,505 | 539,731 | 625,505 | 539,731 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 356,107 | 270,333 | 356,107 | 270,333 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,956,810 | 2,871,036 | 92,400.31 | 89,719.88 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,011,990 | 195,926,716 | 1,960.12 | 1,959.27 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 405,466 | 320,192 | 12,670.81 | 10,006 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 537,725 | 452,451 | 16,803.91 | 14,139.09 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 791,111 | 705,837 | 24,722.22 | 22,057.41 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 708,282 | 622,508 | 708,282 | 622,508 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 711,921 | 626,147 | 711,921 | 626,147 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,711,208 | 97,625,934 | 977.11 | 976.26 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 373,228 | 287,954 | 11,663.38 | 8,998.56 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 790,944 | 705,670 | 24,717 | 22,052.19 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 204,487 | 118,874 | 204,487 | 118,874 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 281,789 | 196,176 | 2,817.89 | 1,961.76 |
| map | stable | 100 | any_first | 1 / entries | 1 | 204,516 | 118,903 | 204,516 | 118,903 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 282,710 | 197,097 | 2,827.10 | 1,970.97 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,487,514 | 1,401,401 | 14,875.14 | 14,014.01 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 847,052 | 760,939 | 26,470.38 | 23,779.34 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 231,079 | 145,466 | 9,243.16 | 5,818.64 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 190,304 | 104,691 | 190,304 | 104,691 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 193,355 | 107,742 | 193,355 | 107,742 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,370,326 | 5,282,314 | 53,703.26 | 52,823.14 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,320,476 | 5,234,363 | 53,204.76 | 52,343.63 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 215,419 | 129,806 | 8,616.76 | 5,192.24 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 224,962 | 139,349 | 8,998.48 | 5,573.96 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,762 | 295,649 | 381,762 | 295,649 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,814 | 118,701 | 204,814 | 118,701 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,520 | 1,660,407 | 54,578.75 | 51,887.72 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,754,805 | 1,668,692 | 54,837.66 | 52,146.62 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,056,467 | 1,970,354 | 64,264.59 | 61,573.56 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,693,999 | 2,605,987 | 26,939.99 | 26,059.87 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,643,200 | 2,557,087 | 26,432 | 25,570.87 |
| map | stable | 100 | find_first | 1 / entries | 1 | 204,506 | 118,893 | 204,506 | 118,893 |
| map | stable | 100 | find_last | 100 / entries | 1 | 282,446 | 196,833 | 2,824.46 | 1,968.33 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 240,967 | 155,354 | 4,724.84 | 3,046.16 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 282,593 | 196,980 | 2,825.93 | 1,969.80 |
| map | stable | 100 | first | 1 / calls | 1 | 205,006 | 119,393 | 205,006 | 119,393 |
| map | stable | 100 | fold | 100 / entries | 1 | 290,617 | 205,004 | 2,906.17 | 2,050.04 |
| map | stable | 100 | for_each | 100 / entries | 1 | 282,777 | 197,164 | 2,827.77 | 1,971.64 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,173,294 | 5,085,282 | 51,732.94 | 50,852.82 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 667,307 | 581,694 | 20,853.34 | 18,177.94 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 190,866 | 105,253 | 190,866 | 105,253 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 190,726 | 105,113 | 190,726 | 105,113 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 193,297 | 107,684 | 193,297 | 107,684 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 193,420 | 107,807 | 193,420 | 107,807 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 377,281 | 291,168 | 377,281 | 291,168 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 380,821 | 294,708 | 380,821 | 294,708 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 96,312 | 11,200 | 96,312 | 11,200 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 225,129 | 139,516 | 9,005.16 | 5,580.64 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 284,535 | 198,922 | 2,845.35 | 1,989.22 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 225,201 | 139,588 | 7,037.53 | 4,362.12 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 230,990 | 145,377 | 7,218.44 | 4,543.03 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 294,228 | 208,615 | 2,942.28 | 2,086.15 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 235,172 | 149,559 | 7,349.12 | 4,673.72 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 252,222 | 166,609 | 2,522.22 | 1,666.09 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 213,480 | 127,867 | 6,671.25 | 3,995.84 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 221,859 | 136,246 | 8,874.36 | 5,449.84 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 216,504 | 130,891 | 8,660.16 | 5,235.64 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 260,096 | 174,483 | 2,600.96 | 1,744.83 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 221,714 | 136,101 | 6,928.56 | 4,253.16 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 216,448 | 130,835 | 8,657.92 | 5,233.40 |
| map | stable | 100 | last | 1 / calls | 1 | 207,538 | 121,925 | 207,538 | 121,925 |
| map | stable | 100 | len | 1 / calls | 1 | 96,310 | 11,198 | 96,310 | 11,198 |
| map | stable | 100 | new | 1 / calls | 1 | 400,390 | 312,779 | 400,390 | 312,779 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,448 | 301,335 | 387,448 | 301,335 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,342 | 294,229 | 380,342 | 294,229 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,243,498 | 5,157,594 | 52,434.98 | 51,575.94 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 376,591 | 290,478 | 376,591 | 290,478 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 380,131 | 294,018 | 380,131 | 294,018 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 239,641 | 154,028 | 9,585.64 | 6,161.12 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 233,556 | 147,943 | 9,342.24 | 5,917.72 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 222,111 | 136,498 | 8,884.44 | 5,459.92 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 216,274 | 130,661 | 8,650.96 | 5,226.44 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 238,439 | 152,826 | 9,537.56 | 6,113.04 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 232,597 | 146,984 | 9,303.88 | 5,879.36 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 467,661 | 381,548 | 467,661 | 381,548 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 204,801 | 118,688 | 204,801 | 118,688 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,715 | 295,602 | 381,715 | 295,602 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 204,759 | 118,646 | 204,759 | 118,646 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,871,142 | 4,785,029 | 48,711.42 | 47,850.29 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,249,759 | 1,163,646 | 39,054.97 | 36,363.94 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 218,815 | 133,202 | 6,837.97 | 4,162.56 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 230,766 | 145,153 | 7,211.44 | 4,536.03 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 218,329 | 132,716 | 6,822.78 | 4,147.38 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 218,319 | 132,706 | 6,822.47 | 4,147.06 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 229,868 | 144,255 | 7,183.38 | 4,507.97 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 229,735 | 144,122 | 7,179.22 | 4,503.81 |
| map | stable | 100 | storage | 1 / calls | 1 | 95,492 | 10,266 | 95,492 | 10,266 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 377,815 | 291,702 | 377,815 | 291,702 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 380,852 | 294,739 | 380,852 | 294,739 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 469,060 | 382,947 | 469,060 | 382,947 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 204,775 | 118,662 | 204,775 | 118,662 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 468,834 | 382,721 | 468,834 | 382,721 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 204,784 | 118,671 | 204,784 | 118,671 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,056,251 | 1,970,138 | 64,257.84 | 61,566.81 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 382,683 | 297,070 | 3,826.83 | 2,970.70 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 256,845 | 171,232 | 8,026.41 | 5,351 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 214,940 | 129,327 | 8,597.60 | 5,173.08 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 224,636 | 139,023 | 8,985.44 | 5,560.92 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,766 | 295,653 | 381,766 | 295,653 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 406,449 | 320,336 | 406,449 | 320,336 |
| map | stable | 100 | values_full | 100 / entries | 1 | 283,601 | 197,988 | 2,836.01 | 1,979.88 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 224,607 | 138,994 | 7,018.97 | 4,343.56 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 224,489 | 138,876 | 8,979.56 | 5,555.04 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 207,312 | 121,699 | 207,312 | 121,699 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,129,980 | 10,044,367 | 1,013.00 | 1,004.44 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 207,341 | 121,728 | 207,341 | 121,728 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,220,001 | 10,134,388 | 1,022.00 | 1,013.44 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 171,208,923 | 170,347,793 | 17,120.89 | 17,034.78 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 1,381,228 | 1,295,115 | 43,163.38 | 40,472.34 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 247,499 | 161,886 | 7,734.34 | 5,058.94 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 198,426 | 112,813 | 198,426 | 112,813 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 195,973 | 110,360 | 195,973 | 110,360 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 594,954,257 | 594,866,229 | 59,495.43 | 59,486.62 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 613,430,987 | 612,569,857 | 61,343.10 | 61,256.99 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 228,422 | 142,809 | 7,138.19 | 4,462.78 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 241,235 | 155,622 | 7,538.59 | 4,863.19 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 626,467 | 540,354 | 626,467 | 540,354 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 212,192 | 126,079 | 212,192 | 126,079 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 3,928,852 | 3,842,739 | 122,776.62 | 120,085.59 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,565,374 | 2,479,261 | 80,167.94 | 77,476.91 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 2,804,234 | 2,718,121 | 87,632.31 | 84,941.28 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 296,687,624 | 296,599,596 | 29,668.76 | 29,659.96 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 309,262,889 | 308,401,759 | 30,926.29 | 30,840.18 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 207,331 | 121,718 | 207,331 | 121,718 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,209,837 | 10,124,224 | 1,020.98 | 1,012.42 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,688,267 | 5,602,654 | 1,137.43 | 1,120.31 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,209,984 | 10,124,371 | 1,021.00 | 1,012.44 |
| map | stable | 10,000 | first | 1 / calls | 1 | 207,831 | 122,218 | 207,831 | 122,218 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,029,799 | 10,944,186 | 1,102.98 | 1,094.42 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,299,259 | 10,213,646 | 1,029.93 | 1,021.36 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 594,818,642 | 594,730,588 | 59,481.86 | 59,473.06 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,627,016 | 1,541,526 | 50,844.25 | 48,172.69 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 198,975 | 113,362 | 198,975 | 113,362 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 198,845 | 113,232 | 198,845 | 113,232 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 195,912 | 110,299 | 195,912 | 110,299 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 196,025 | 110,412 | 196,025 | 110,412 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 624,200 | 538,087 | 624,200 | 538,087 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 631,039 | 544,926 | 631,039 | 544,926 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,431 | 11,218 | 96,431 | 11,218 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 241,458 | 155,845 | 7,545.56 | 4,870.16 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,419,817 | 10,334,204 | 1,041.98 | 1,033.42 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 237,796 | 152,183 | 7,431.12 | 4,755.72 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 265,968 | 180,355 | 8,311.50 | 5,636.09 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,835,778 | 10,750,165 | 1,083.58 | 1,075.02 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 262,746 | 177,133 | 8,210.81 | 5,535.41 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,372,323 | 7,286,710 | 737.23 | 728.67 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 224,783 | 139,170 | 7,024.47 | 4,349.06 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 260,015 | 174,294 | 8,125.47 | 5,446.69 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 229,646 | 144,033 | 7,176.44 | 4,501.03 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,683,975 | 7,598,362 | 768.40 | 759.84 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 250,253 | 164,640 | 7,820.41 | 5,145 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 229,768 | 144,155 | 7,180.25 | 4,504.84 |
| map | stable | 10,000 | last | 1 / calls | 1 | 216,090 | 130,477 | 216,090 | 130,477 |
| map | stable | 10,000 | len | 1 / calls | 1 | 96,429 | 11,216 | 96,429 | 11,216 |
| map | stable | 10,000 | new | 1 / calls | 1 | 400,437 | 312,808 | 400,437 | 312,808 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,237 | 302,124 | 388,237 | 302,124 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 466,429 | 380,316 | 466,429 | 380,316 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 601,811,653 | 600,064,911 | 60,181.17 | 60,006.49 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 623,510 | 537,397 | 623,510 | 537,397 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 630,349 | 544,236 | 630,349 | 544,236 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 443,167 | 357,446 | 13,848.97 | 11,170.19 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 412,066 | 326,453 | 12,877.06 | 10,201.66 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 260,371 | 174,650 | 8,136.59 | 5,457.81 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 229,547 | 143,934 | 7,173.34 | 4,497.94 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 441,963 | 356,242 | 13,811.34 | 11,132.56 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 411,106 | 325,493 | 12,847.06 | 10,171.66 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 462,909 | 376,796 | 462,909 | 376,796 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 212,471 | 126,358 | 212,471 | 126,358 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 626,420 | 540,307 | 626,420 | 540,307 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 212,137 | 126,024 | 212,137 | 126,024 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 574,740,648 | 573,879,518 | 57,474.06 | 57,387.95 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,355,032 | 2,268,919 | 73,594.75 | 70,903.72 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 252,009 | 166,396 | 7,875.28 | 5,199.88 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 265,486 | 179,873 | 8,296.44 | 5,621.03 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 251,523 | 165,910 | 7,860.09 | 5,184.69 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 251,513 | 165,900 | 7,859.78 | 5,184.38 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 264,846 | 179,233 | 8,276.44 | 5,601.03 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 264,455 | 178,842 | 8,264.22 | 5,588.81 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 95,488 | 10,275 | 95,488 | 10,275 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 624,735 | 538,622 | 624,735 | 538,622 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 631,071 | 544,958 | 631,071 | 544,958 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 463,630 | 377,517 | 463,630 | 377,517 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 212,461 | 126,348 | 212,461 | 126,348 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 463,403 | 377,290 | 463,403 | 377,290 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 212,455 | 126,342 | 212,455 | 126,342 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,810,610 | 2,724,497 | 87,831.56 | 85,140.53 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,200,165 | 20,114,552 | 2,020.02 | 2,011.46 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 269,440 | 183,827 | 8,420 | 5,744.59 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 227,914 | 142,301 | 7,122.31 | 4,446.91 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 240,682 | 155,069 | 7,521.31 | 4,845.91 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 626,471 | 540,358 | 626,471 | 540,358 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 824,064 | 737,951 | 824,064 | 737,951 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,369,383 | 10,283,770 | 1,036.94 | 1,028.38 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 237,202 | 151,589 | 7,412.56 | 4,737.16 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 240,745 | 155,132 | 7,523.28 | 4,847.88 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 206,142 | 120,529 | 206,142 | 120,529 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,521,600 | 98,435,987 | 985.22 | 984.36 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 206,171 | 120,558 | 206,171 | 120,558 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,421,621 | 99,336,008 | 994.22 | 993.36 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,951,750,741 | 2,943,311,667 | 29,517.51 | 29,433.12 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,173,460 | 2,087,347 | 67,920.62 | 65,229.59 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 252,955 | 167,342 | 7,904.84 | 5,229.44 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 204,469 | 118,856 | 204,469 | 118,856 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 197,553 | 111,940 | 197,553 | 111,940 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,062,075,777 | 6,061,987,749 | 60,620.76 | 60,619.88 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,206,843,761 | 6,198,404,687 | 62,068.44 | 61,984.05 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 232,996 | 147,383 | 7,281.12 | 4,605.72 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 245,933 | 160,320 | 7,685.41 | 5,010 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,547 | 555,434 | 641,547 | 555,434 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,195 | 123,082 | 209,195 | 123,082 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,352 | 8,671,239 | 273,667.25 | 270,976.22 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,714,681 | 2,628,568 | 84,833.78 | 82,142.75 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,443,916 | 3,357,803 | 107,622.38 | 104,931.34 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,069,363,362 | 3,069,275,334 | 30,693.63 | 30,692.75 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,162,453,598 | 3,154,014,524 | 31,624.54 | 31,540.15 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 206,161 | 120,548 | 206,161 | 120,548 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,321,457 | 99,235,844 | 993.21 | 992.36 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,168,150 | 54,082,537 | 1,083.34 | 1,081.63 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,321,604 | 99,235,991 | 993.22 | 992.36 |
| map | stable | 100,000 | first | 1 / calls | 1 | 206,661 | 121,048 | 206,661 | 121,048 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,521,419 | 107,435,806 | 1,075.21 | 1,074.36 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,220,879 | 100,135,266 | 1,002.21 | 1,001.35 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,059,227,011 | 6,059,138,957 | 60,592.27 | 60,591.39 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,624,236 | 1,538,746 | 50,757.38 | 48,085.81 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 205,018 | 119,405 | 205,018 | 119,405 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 204,888 | 119,275 | 204,888 | 119,275 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 197,492 | 111,879 | 197,492 | 111,879 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 197,605 | 111,992 | 197,605 | 111,992 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 640,048 | 553,935 | 640,048 | 553,935 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 625,602 | 539,489 | 625,602 | 539,489 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,431 | 11,218 | 96,431 | 11,218 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 246,156 | 160,543 | 7,692.38 | 5,016.97 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,421,437 | 101,335,824 | 1,014.21 | 1,013.36 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 227,625 | 142,012 | 7,113.28 | 4,437.88 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 280,028 | 194,415 | 8,750.88 | 6,075.47 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,415,536 | 105,329,923 | 1,054.16 | 1,053.30 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 283,272 | 197,659 | 8,852.25 | 6,176.84 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,021,511 | 70,935,898 | 710.22 | 709.36 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 216,263 | 130,650 | 6,758.22 | 4,082.81 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 271,908 | 186,295 | 8,497.12 | 5,821.72 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 234,150 | 148,537 | 7,317.19 | 4,641.78 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,928,568 | 73,842,955 | 739.29 | 738.43 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 270,035 | 184,422 | 8,438.59 | 5,763.19 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 234,342 | 148,729 | 7,323.19 | 4,647.78 |
| map | stable | 100,000 | last | 1 / calls | 1 | 219,343 | 133,736 | 219,343 | 133,736 |
| map | stable | 100,000 | len | 1 / calls | 1 | 96,429 | 11,216 | 96,429 | 11,216 |
| map | stable | 100,000 | new | 1 / calls | 1 | 400,437 | 312,808 | 400,437 | 312,808 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,325 | 298,212 | 384,325 | 298,212 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,053 | 383,940 | 470,053 | 383,940 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,726,902,359 | 7,709,775,414 | 77,269.02 | 77,097.75 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 639,358 | 553,245 | 639,358 | 553,245 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 624,912 | 538,799 | 624,912 | 538,799 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 535,060 | 449,447 | 16,720.62 | 14,045.22 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 496,640 | 411,027 | 15,520 | 12,844.59 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 272,934 | 187,321 | 8,529.19 | 5,853.78 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 234,051 | 148,438 | 7,314.09 | 4,638.69 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 533,648 | 448,035 | 16,676.50 | 14,001.09 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 495,590 | 409,977 | 15,487.19 | 12,811.78 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 478,373 | 392,260 | 478,373 | 392,260 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 209,474 | 123,361 | 209,474 | 123,361 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 641,500 | 555,387 | 641,500 | 555,387 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 209,140 | 123,027 | 209,140 | 123,027 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,659,175,360 | 6,650,736,286 | 66,591.75 | 66,507.36 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,386,403 | 2,300,290 | 74,575.09 | 71,884.06 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 267,747 | 182,134 | 8,367.09 | 5,691.69 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 280,526 | 194,913 | 8,766.44 | 6,091.03 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 267,261 | 181,648 | 8,351.91 | 5,676.50 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 267,251 | 181,638 | 8,351.59 | 5,676.19 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 278,906 | 193,293 | 8,715.81 | 6,040.41 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 279,495 | 193,882 | 8,734.22 | 6,058.81 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 95,488 | 10,275 | 95,488 | 10,275 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 640,583 | 554,470 | 640,583 | 554,470 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 625,634 | 539,521 | 625,634 | 539,521 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 479,153 | 393,040 | 479,153 | 393,040 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 209,951 | 123,838 | 209,951 | 123,838 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 478,867 | 392,754 | 478,867 | 392,754 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 209,458 | 123,345 | 209,458 | 123,345 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,450,311 | 3,364,198 | 107,822.22 | 105,131.19 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,221,785 | 199,136,172 | 1,992.22 | 1,991.36 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 259,269 | 173,656 | 8,102.16 | 5,426.75 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 232,488 | 146,875 | 7,265.25 | 4,589.84 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 245,610 | 159,997 | 7,675.31 | 4,999.91 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 641,551 | 555,438 | 641,551 | 555,438 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 815,630 | 729,517 | 815,630 | 729,517 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,921,003 | 100,835,390 | 1,009.21 | 1,008.35 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 227,031 | 141,418 | 7,094.72 | 4,419.31 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 245,443 | 159,830 | 7,670.09 | 4,994.69 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 316,000 | 230,770 | 9,875 | 7,211.56 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 106,659 | 21,385 | 106,659 | 21,385 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 100,888 | 15,759 | 100,888 | 15,759 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,439,509 | 1,353,696 | 44,984.66 | 42,303 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 211,947 | 126,235 | 211,947 | 126,235 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 331,285 | 246,055 | 10,352.66 | 7,689.22 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 106,764 | 21,490 | 106,764 | 21,490 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 101,395 | 16,266 | 101,395 | 16,266 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 240,240 | 155,111 | 2,402.40 | 1,551.11 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 238,843 | 153,714 | 2,388.43 | 1,537.14 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,790,142 | 1,703,833 | 55,941.94 | 53,244.78 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 221,959 | 135,884 | 221,959 | 135,884 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,359 | 10,469 | 95,359 | 10,469 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,495 | 27,366 | 112,495 | 27,366 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,825 | 59,696 | 4,525.78 | 1,865.50 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,725 | 103,596 | 1,887.25 | 1,035.96 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 240,301 | 155,172 | 2,403.01 | 1,551.72 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,372 | 102,243 | 1,873.72 | 1,022.43 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,817 | 153,688 | 2,388.17 | 1,536.88 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,368 | 10,478 | 95,368 | 10,478 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,036,255 | 4,950,394 | 50,362.55 | 49,503.94 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,530,292 | 2,444,479 | 79,071.62 | 76,389.97 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,278 | 40,421 | 126,278 | 40,421 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 326,181 | 240,469 | 326,181 | 240,469 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 111,586 | 26,457 | 111,586 | 26,457 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 245,333 | 159,939 | 245,333 | 159,939 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 235,205 | 149,811 | 235,205 | 149,811 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 218,190 | 133,061 | 2,181.90 | 1,330.61 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 259,925 | 174,796 | 2,599.25 | 1,747.96 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 233,095 | 147,701 | 233,095 | 147,701 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 91,295 | 6,405 | 91,295 | 6,405 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,703,286 | 1,617,785 | 53,227.69 | 50,555.78 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 350,409 | 264,912 | 350,409 | 264,912 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 264,842 | 179,358 | 264,842 | 179,358 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 4,240,870 | 4,154,790 | 132,527.19 | 129,837.19 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 618,279 | 532,199 | 618,279 | 532,199 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,718,571 | 1,633,070 | 53,705.34 | 51,033.44 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 350,505 | 265,008 | 350,505 | 265,008 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 345,331 | 259,847 | 345,331 | 259,847 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,198,827 | 15,113,343 | 1,519.88 | 1,511.33 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,098,545 | 15,013,061 | 1,509.85 | 1,501.31 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 2,522,808 | 2,436,727 | 78,837.75 | 76,147.72 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 864,054 | 777,601 | 864,054 | 777,601 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 95,851 | 10,720 | 95,851 | 10,720 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 360,102 | 274,618 | 360,102 | 274,618 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 381,829 | 296,345 | 11,932.16 | 9,260.78 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,951,429 | 9,865,945 | 995.14 | 986.59 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,198,888 | 15,113,404 | 1,519.89 | 1,511.34 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,851,185 | 9,765,701 | 985.12 | 976.57 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,098,519 | 15,013,035 | 1,509.85 | 1,501.30 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 95,860 | 10,729 | 95,860 | 10,729 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 539,578,295 | 537,860,430 | 53,957.83 | 53,786.04 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,262,611 | 8,176,531 | 258,206.59 | 255,516.59 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 368,550 | 282,470 | 368,550 | 282,470 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,091,303 | 1,005,223 | 1,091,303 | 1,005,223 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 359,150 | 273,666 | 359,150 | 273,666 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 580,693 | 495,299 | 580,693 | 495,299 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 493,503 | 408,133 | 493,503 | 408,133 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,608,442 | 13,522,958 | 1,360.84 | 1,352.30 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,694,128 | 17,608,644 | 1,769.41 | 1,760.86 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 309,773 | 224,390 | 309,773 | 224,390 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 91,787 | 6,656 | 91,787 | 6,656 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,509,023 | 4,423,525 | 140,906.97 | 138,235.16 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 267,793 | 182,277 | 267,793 | 182,277 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 342,122 | 256,635 | 342,122 | 256,635 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,325,903 | 12,239,819 | 385,184.47 | 382,494.34 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 695,599 | 609,529 | 695,599 | 609,529 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,524,308 | 6,438,810 | 203,884.62 | 201,212.81 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 267,898 | 182,382 | 267,898 | 182,382 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 422,620 | 337,133 | 422,620 | 337,133 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,767,731 | 149,682,244 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,767,572 | 148,682,085 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,535,885 | 2,449,804 | 79,246.41 | 76,556.38 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 854,492 | 768,059 | 854,492 | 768,059 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,835 | 10,701 | 95,835 | 10,701 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 280,119 | 194,632 | 280,119 | 194,632 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,783 | 376,296 | 14,430.72 | 11,759.25 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,287,208 | 97,201,721 | 972.87 | 972.02 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,767,792 | 149,682,305 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,287,527 | 96,202,040 | 962.88 | 962.02 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,767,546 | 148,682,059 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,844 | 10,710 | 95,844 | 10,710 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,524,250,051 | 5,507,425,479 | 55,242.50 | 55,074.25 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,569,280 | 24,483,196 | 767,790 | 765,099.88 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,719 | 202,620 | 288,719 | 202,620 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,739,104 | 1,653,034 | 1,739,104 | 1,653,034 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 279,278 | 193,791 | 279,278 | 193,791 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 498,022 | 412,628 | 498,022 | 412,628 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 574,092 | 488,747 | 574,092 | 488,747 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,608,859 | 134,523,372 | 1,346.09 | 1,345.23 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,333,328 | 175,247,841 | 1,753.33 | 1,752.48 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 324,549 | 239,204 | 324,549 | 239,204 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 91,771 | 6,637 | 91,771 | 6,637 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 625,192 | 539,589 | 19,537.25 | 16,862.16 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 196,120 | 110,507 | 196,120 | 110,507 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 190,876 | 105,273 | 190,876 | 105,273 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,068,591 | 1,982,405 | 64,643.47 | 61,950.16 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 389,465 | 303,279 | 389,465 | 303,279 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 664,885 | 579,282 | 20,777.66 | 18,102.56 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 196,234 | 110,621 | 196,234 | 110,621 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 191,235 | 105,632 | 191,235 | 105,632 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 334,282 | 248,679 | 3,342.82 | 2,486.79 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 332,880 | 247,277 | 3,328.80 | 2,472.77 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,156,212 | 2,069,770 | 67,381.62 | 64,680.31 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,410 | 305,105 | 391,410 | 305,105 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,218 | 11,097 | 96,218 | 11,097 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 202,465 | 116,862 | 202,465 | 116,862 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 234,880 | 149,277 | 7,340 | 4,664.91 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,567 | 196,964 | 2,825.67 | 1,969.64 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,343 | 248,740 | 3,343.43 | 2,487.40 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 281,203 | 195,600 | 2,812.03 | 1,956 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 332,854 | 247,251 | 3,328.54 | 2,472.51 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,227 | 11,106 | 96,227 | 11,106 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,437,323 | 5,351,135 | 54,373.23 | 53,511.35 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,990,045 | 2,903,859 | 93,438.91 | 90,745.59 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 215,904 | 129,708 | 215,904 | 129,708 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 503,360 | 417,174 | 503,360 | 417,174 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 201,279 | 115,676 | 201,279 | 115,676 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 355,645 | 269,901 | 355,645 | 269,901 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 334,548 | 248,804 | 334,548 | 248,804 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 326,177 | 240,574 | 3,261.77 | 2,405.74 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 389,841 | 304,238 | 3,898.41 | 3,042.38 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 324,030 | 238,286 | 324,030 | 238,286 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 92,034 | 6,913 | 92,034 | 6,913 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,404,125 | 1,318,505 | 43,878.91 | 41,203.28 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 203,410 | 117,804 | 203,410 | 117,804 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 198,017 | 112,288 | 198,017 | 112,288 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 5,090,757 | 5,004,565 | 159,086.16 | 156,392.66 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 722,782 | 636,470 | 722,782 | 636,470 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,443,818 | 1,358,198 | 45,119.31 | 42,443.69 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 203,515 | 117,909 | 203,515 | 117,909 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 198,619 | 112,890 | 198,619 | 112,890 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,780,234 | 15,694,505 | 1,578.02 | 1,569.45 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,679,841 | 15,594,112 | 1,567.98 | 1,559.41 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 2,999,283 | 2,912,842 | 93,727.59 | 91,026.31 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 952,797 | 866,138 | 952,797 | 866,138 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 96,799 | 11,320 | 96,799 | 11,320 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 213,291 | 127,562 | 213,291 | 127,562 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 396,767 | 311,038 | 12,398.97 | 9,719.94 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,478,371 | 10,392,642 | 1,047.84 | 1,039.26 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,780,295 | 15,694,566 | 1,578.03 | 1,569.46 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,378,016 | 10,292,287 | 1,037.80 | 1,029.23 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,679,815 | 15,594,086 | 1,567.98 | 1,559.41 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 96,808 | 11,329 | 96,808 | 11,329 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 638,975,030 | 637,253,016 | 63,897.50 | 63,725.30 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,286,866 | 9,200,663 | 290,214.56 | 287,520.72 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 222,649 | 136,235 | 222,649 | 136,235 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,205,109 | 1,118,797 | 1,205,109 | 1,118,797 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 212,347 | 126,618 | 212,347 | 126,618 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 514,752 | 429,267 | 514,752 | 429,267 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 513,052 | 427,437 | 513,052 | 427,437 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 16,150,207 | 16,064,478 | 1,615.02 | 1,606.45 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 23,093,334 | 23,007,605 | 2,309.33 | 2,300.76 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 342,980 | 257,365 | 342,980 | 257,365 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 92,735 | 7,256 | 92,735 | 7,256 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 849,855 | 764,129 | 26,557.97 | 23,879.03 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 200,974 | 115,137 | 200,974 | 115,137 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 195,384 | 109,540 | 195,384 | 109,540 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,100,777 | 13,014,455 | 409,399.28 | 406,701.72 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 799,870 | 713,430 | 799,870 | 713,430 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 889,548 | 803,822 | 27,798.38 | 25,119.44 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 201,079 | 115,242 | 201,079 | 115,242 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 196,097 | 110,253 | 196,097 | 110,253 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,759,762 | 154,673,905 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,759,382 | 153,673,525 | 1,537.59 | 1,536.74 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 2,947,181 | 2,860,868 | 92,099.41 | 89,402.12 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 947,919 | 861,126 | 947,919 | 861,126 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,917 | 11,450 | 96,917 | 11,450 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 213,368 | 127,524 | 213,368 | 127,524 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 396,583 | 310,739 | 12,393.22 | 9,710.59 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,774 | 101,643,917 | 1,017.30 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,823 | 154,673,966 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,729,436 | 100,643,579 | 1,007.29 | 1,006.44 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,356 | 153,673,499 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,926 | 11,459 | 96,926 | 11,459 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,556,762,842 | 6,539,883,028 | 65,567.63 | 65,398.83 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,525,504 | 23,439,182 | 735,172 | 732,474.44 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 222,545 | 136,132 | 222,545 | 136,132 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,857,711 | 1,771,271 | 1,857,711 | 1,771,271 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 212,533 | 126,689 | 212,533 | 126,689 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 520,883 | 435,274 | 520,883 | 435,274 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 510,549 | 424,806 | 510,549 | 424,806 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,071,897 | 157,986,040 | 1,580.72 | 1,579.86 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,653,922 | 227,568,065 | 2,276.54 | 2,275.68 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 343,535 | 257,667 | 343,535 | 257,667 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,755 | 7,288 | 92,755 | 7,288 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,141,620 | 7,055,846 | 71,416.20 | 70,558.46 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,669,988 | 2,584,598 | 83,437.12 | 80,768.69 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,209 | 92,319 | 177,209 | 92,319 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,482 | 91,592 | 176,482 | 91,592 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,117 | 101,843 | 187,117 | 101,843 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,020 | 325,666 | 15,808.46 | 12,525.62 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,722 | 302,269 | 19,386.10 | 15,113.45 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 335,612 | 250,123 | 22,374.13 | 16,674.87 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,523 | 348,633 | 4,335.23 | 3,486.33 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 359,142 | 274,252 | 3,591.42 | 2,742.52 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 358,932 | 273,542 | 358,932 | 273,542 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 198,740 | 113,850 | 198,740 | 113,850 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 254,531 | 169,641 | 7,954.09 | 5,301.28 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,235 | 92,345 | 177,235 | 92,345 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,403 | 145,513 | 7,200.09 | 4,547.28 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,481 | 91,591 | 176,481 | 91,591 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 356,828 | 271,438 | 356,828 | 271,438 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,500,340 | 1,414,950 | 46,885.62 | 44,217.19 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,575 | 298,185 | 383,575 | 298,185 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,336 | 10,446 | 95,336 | 10,446 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 438,170 | 353,280 | 4,381.70 | 3,532.80 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 272,998 | 188,108 | 8,531.19 | 5,878.38 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,807 | 348,917 | 4,338.07 | 3,489.17 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 431,282 | 346,392 | 4,312.82 | 3,463.92 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 195,019 | 110,129 | 195,019 | 110,129 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,323 | 10,433 | 95,323 | 10,433 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 178,742 | 93,852 | 178,742 | 93,852 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 176,059 | 91,169 | 176,059 | 91,169 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,843 | 157,568 | 244,843 | 157,568 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 280,716 | 195,826 | 8,772.38 | 6,119.56 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 321,445 | 236,555 | 13,393.54 | 9,856.46 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,889,246 | 2,803,633 | 28,892.46 | 28,036.33 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 554,790 | 469,900 | 5,547.90 | 4,699 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,624 | 129,734 | 214,624 | 129,734 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 320,385 | 235,495 | 10,012.03 | 7,359.22 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 356,115 | 270,725 | 356,115 | 270,725 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 382,862 | 297,472 | 382,862 | 297,472 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 357,338 | 272,448 | 14,293.52 | 10,897.92 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 360,496 | 275,606 | 14,419.84 | 11,024.24 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 387,544 | 302,154 | 387,544 | 302,154 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,571 | 107,181 | 192,571 | 107,181 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 358,919 | 273,529 | 358,919 | 273,529 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 384,922 | 299,532 | 384,922 | 299,532 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 389,638 | 304,248 | 389,638 | 304,248 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,980 | 90,590 | 175,980 | 90,590 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 434,653 | 349,763 | 4,346.53 | 3,497.63 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 430,966 | 346,076 | 4,309.66 | 3,460.76 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 359,508 | 274,618 | 3,595.08 | 2,746.18 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 358,066 | 273,176 | 3,580.66 | 2,731.76 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 957,451,037 | 956,593,297 | 95,745.10 | 95,659.33 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 5,737,367 | 5,651,977 | 179,292.72 | 176,624.28 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 258,157 | 173,267 | 258,157 | 173,267 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,562 | 12,672 | 97,562 | 12,672 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,934 | 101,681 | 186,934 | 101,681 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,895 | 326,387 | 15,842.12 | 12,553.35 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,534 | 302,026 | 19,376.70 | 15,101.30 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 335,177 | 250,048 | 22,345.13 | 16,669.87 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,003,526 | 27,918,636 | 2,800.35 | 2,791.86 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,327,085 | 18,242,195 | 1,832.71 | 1,824.22 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 449,265 | 363,875 | 449,265 | 363,875 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,270 | 203,380 | 288,270 | 203,380 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,165,913 | 1,081,023 | 36,434.78 | 33,781.97 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,183 | 173,293 | 258,183 | 173,293 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 185,844 | 100,954 | 5,807.62 | 3,154.81 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,561 | 12,671 | 97,561 | 12,671 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 446,213 | 360,823 | 446,213 | 360,823 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,579,934 | 1,494,166 | 49,372.94 | 46,692.69 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 556,231 | 470,370 | 556,231 | 470,370 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,227,073 | 26,142,183 | 2,622.71 | 2,614.22 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,162,408 | 1,077,518 | 36,325.25 | 33,672.44 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,757,410 | 25,672,520 | 2,575.74 | 2,567.25 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,793,385 | 27,708,495 | 2,779.34 | 2,770.85 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 187,617 | 102,727 | 187,617 | 102,727 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 259,581 | 174,691 | 259,581 | 174,691 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 97,141 | 12,251 | 97,141 | 12,251 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 244,843 | 157,568 | 244,843 | 157,568 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,171,107 | 1,086,087 | 36,597.09 | 33,940.22 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,170,866 | 1,085,846 | 36,589.56 | 33,932.69 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 516,091,573 | 514,381,640 | 51,609.16 | 51,438.16 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,093,461 | 2,008,571 | 8,177.58 | 7,845.98 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,386 | 28,496 | 113,386 | 28,496 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,754 | 1,138,734 | 38,242.31 | 35,585.44 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 445,500 | 360,110 | 445,500 | 360,110 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 555,518 | 469,657 | 555,518 | 469,657 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,216,315 | 1,131,425 | 38,009.84 | 35,357.03 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,217,026 | 1,132,006 | 38,032.06 | 35,375.19 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 577,357 | 491,967 | 577,357 | 491,967 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,179 | 20,789 | 106,179 | 20,789 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 449,252 | 363,862 | 449,252 | 363,862 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 558,658 | 472,797 | 558,658 | 472,797 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 580,399 | 495,009 | 580,399 | 495,009 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 97,060 | 11,670 | 97,060 | 11,670 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,916,656 | 25,831,766 | 2,591.67 | 2,583.18 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,793,069 | 27,708,179 | 2,779.31 | 2,770.82 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,327,451 | 18,242,561 | 1,832.75 | 1,824.26 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,266,609 | 18,181,719 | 1,826.66 | 1,818.17 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 15,807,158,317 | 15,798,752,465 | 158,071.58 | 157,987.52 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,049,688 | 9,964,298 | 314,052.75 | 311,384.31 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,765 | 253,875 | 338,765 | 253,875 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,038 | 173,148 | 258,038 | 173,148 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,186 | 96,296 | 60,395.33 | 32,098.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,934 | 101,681 | 186,934 | 101,681 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,895 | 326,387 | 15,842.12 | 12,553.35 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,534 | 302,026 | 19,376.70 | 15,101.30 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 335,177 | 250,048 | 22,345.13 | 16,669.87 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 278,906,929 | 278,822,039 | 2,789.07 | 2,788.22 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,107,241 | 182,022,351 | 1,821.07 | 1,820.22 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 546,455 | 461,065 | 546,455 | 461,065 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,335 | 300,445 | 385,335 | 300,445 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,065,204 | 3,980,314 | 127,037.62 | 124,384.81 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 338,791 | 253,901 | 338,791 | 253,901 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,076 | 276,186 | 11,283.62 | 8,630.81 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,037 | 173,147 | 258,037 | 173,147 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 542,795 | 457,405 | 542,795 | 457,405 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,754,002 | 3,668,612 | 117,312.56 | 114,644.12 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 749,916 | 664,526 | 749,916 | 664,526 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,606,670 | 283,521,780 | 2,836.07 | 2,835.22 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,466,571 | 2,381,681 | 77,080.34 | 74,427.53 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 278,907,007 | 278,822,117 | 2,789.07 | 2,788.22 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,806,788 | 276,721,898 | 2,768.07 | 2,767.22 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 374,562 | 289,672 | 374,562 | 289,672 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,191 | 255,301 | 340,191 | 255,301 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,619 | 172,729 | 257,619 | 172,729 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,843 | 157,568 | 244,843 | 157,568 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,468,109 | 2,383,089 | 77,128.41 | 74,471.53 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,913,943 | 2,828,923 | 91,060.72 | 88,403.84 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 10,191,722,173 | 10,174,958,663 | 101,917.22 | 101,749.59 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,002,872 | 9,917,982 | 39,073.72 | 38,742.12 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,503 | 18,613 | 103,503 | 18,613 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,310 | 2,568,290 | 82,915.94 | 80,259.06 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 542,082 | 456,692 | 542,082 | 456,692 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 749,203 | 663,813 | 749,203 | 663,813 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,915,949 | 2,831,059 | 91,123.41 | 88,470.59 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,916,914 | 2,831,894 | 91,153.56 | 88,496.69 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 778,015 | 692,625 | 778,015 | 692,625 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,250 | 207,860 | 293,250 | 207,860 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 546,442 | 461,052 | 546,442 | 461,052 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 752,819 | 667,429 | 752,819 | 667,429 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 781,665 | 696,275 | 781,665 | 696,275 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,536 | 172,146 | 257,536 | 172,146 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,506,253 | 280,421,363 | 2,805.06 | 2,804.21 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,806,472 | 276,721,582 | 2,768.06 | 2,767.22 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,107,401 | 182,022,511 | 1,821.07 | 1,820.23 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,506,765 | 181,421,875 | 1,815.07 | 1,814.22 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,223,352 | 8,137,228 | 82,233.52 | 81,372.28 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,023,070 | 2,937,330 | 94,470.94 | 91,791.56 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,869 | 18,629 | 103,869 | 18,629 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,982 | 17,742 | 102,982 | 17,742 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,087 | 97,975 | 61,029 | 32,658.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,878 | 106,382 | 191,878 | 106,382 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 508,208 | 422,311 | 19,546.46 | 16,242.73 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 481,929 | 396,359 | 24,096.45 | 19,817.95 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 427,982 | 342,225 | 28,532.13 | 22,815 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 456,027 | 370,787 | 4,560.27 | 3,707.87 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 381,646 | 296,406 | 3,816.46 | 2,964.06 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 370,247 | 284,507 | 370,247 | 284,507 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 125,404 | 40,164 | 125,404 | 40,164 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 402,521 | 317,281 | 12,578.78 | 9,915.03 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 103,899 | 18,659 | 103,899 | 18,659 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,383 | 220,143 | 9,543.22 | 6,879.47 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,985 | 17,745 | 102,985 | 17,745 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 363,585 | 277,845 | 363,585 | 277,845 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,553,049 | 1,467,309 | 48,532.78 | 45,853.41 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,532 | 302,792 | 388,532 | 302,792 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,320 | 11,094 | 96,320 | 11,094 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 460,674 | 375,434 | 4,606.74 | 3,754.34 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 284,622 | 199,382 | 8,894.44 | 6,230.69 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 456,311 | 371,071 | 4,563.11 | 3,710.71 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,786 | 368,546 | 4,537.86 | 3,685.46 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 121,683 | 36,443 | 121,683 | 36,443 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 105,406 | 20,166 | 105,406 | 20,166 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,563 | 17,323 | 102,563 | 17,323 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 406,113 | 318,502 | 406,113 | 318,502 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 292,351 | 207,100 | 9,135.97 | 6,471.88 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 331,494 | 246,243 | 13,812.25 | 10,260.12 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 2,939,134 | 2,853,063 | 29,391.34 | 28,530.63 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 599,150 | 513,910 | 5,991.50 | 5,139.10 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,657 | 55,417 | 140,657 | 55,417 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 331,580 | 246,329 | 10,361.88 | 7,697.78 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 362,872 | 277,132 | 362,872 | 277,132 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 387,819 | 302,079 | 387,819 | 302,079 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 367,714 | 282,474 | 14,708.56 | 11,298.96 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 370,686 | 285,435 | 14,827.44 | 11,417.40 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 398,213 | 312,473 | 398,213 | 312,473 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 119,259 | 33,519 | 119,259 | 33,519 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 370,234 | 284,494 | 370,234 | 284,494 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,087 | 306,347 | 392,087 | 306,347 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 404,865 | 319,125 | 404,865 | 319,125 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,668 | 16,928 | 102,668 | 16,928 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 457,157 | 371,917 | 4,571.57 | 3,719.17 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,470 | 368,230 | 4,534.70 | 3,682.30 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 382,012 | 296,772 | 3,820.12 | 2,967.72 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 380,570 | 295,330 | 3,805.70 | 2,953.30 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,105,738,667 | 1,104,877,427 | 110,573.87 | 110,487.74 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 6,523,864 | 6,438,124 | 203,870.75 | 201,191.38 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,610 | 21,387 | 106,610 | 21,387 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,691 | 16,434 | 101,691 | 16,434 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,293 | 98,095 | 61,097.67 | 32,698.33 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,691 | 186,216 | 271,691 | 186,216 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 513,340 | 427,638 | 19,743.85 | 16,447.62 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 484,079 | 398,598 | 24,203.95 | 19,929.90 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 429,477 | 343,877 | 28,631.80 | 22,925.13 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,860,508 | 29,775,268 | 2,986.05 | 2,977.53 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,184,067 | 20,098,827 | 2,018.41 | 2,009.88 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 544,299 | 458,559 | 544,299 | 458,559 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 137,698 | 52,458 | 137,698 | 52,458 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 699,187 | 614,065 | 21,849.59 | 19,189.53 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 107,688 | 22,448 | 107,688 | 22,448 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 319,862 | 234,750 | 9,995.69 | 7,335.94 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,690 | 16,433 | 101,690 | 16,433 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 375,780 | 290,040 | 375,780 | 290,040 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,754,756 | 1,668,692 | 54,836.12 | 52,146.62 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 717,295 | 631,067 | 717,295 | 631,067 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 28,084,055 | 27,998,815 | 2,808.41 | 2,799.88 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 536,796 | 451,556 | 16,774.88 | 14,111.12 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,614,392 | 27,529,152 | 2,761.44 | 2,752.92 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,650,367 | 29,565,127 | 2,965.04 | 2,956.51 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 111,875 | 26,618 | 111,875 | 26,618 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 108,034 | 22,798 | 108,034 | 22,798 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,266 | 16,009 | 101,266 | 16,009 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 406,117 | 318,506 | 406,117 | 318,506 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 544,983 | 459,732 | 17,030.72 | 14,366.62 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,953 | 540,702 | 19,561.03 | 16,896.94 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 557,467,669 | 555,752,873 | 55,746.77 | 55,575.29 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,143,507 | 2,058,267 | 8,373.07 | 8,040.11 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,180 | 31,923 | 117,180 | 31,923 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 518,746 | 433,495 | 16,210.81 | 13,546.72 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 375,067 | 289,327 | 375,067 | 289,327 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 716,582 | 630,354 | 716,582 | 630,354 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 670,507 | 585,267 | 20,953.34 | 18,289.59 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 672,678 | 587,427 | 21,021.19 | 18,357.09 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 751,157 | 665,417 | 751,157 | 665,417 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 110,461 | 24,704 | 110,461 | 24,704 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 544,286 | 458,546 | 544,286 | 458,546 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 721,336 | 635,108 | 721,336 | 635,108 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 759,666 | 673,926 | 759,666 | 673,926 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,373 | 15,616 | 101,373 | 15,616 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,773,638 | 27,688,398 | 2,777.36 | 2,768.84 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,650,051 | 29,564,811 | 2,965.01 | 2,956.48 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,184,433 | 20,099,193 | 2,018.44 | 2,009.92 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,123,591 | 20,038,351 | 2,012.36 | 2,003.84 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,721,486,407 | 17,713,046,255 | 177,214.86 | 177,130.46 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 10,923,720 | 10,837,980 | 341,366.25 | 338,686.88 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 108,104 | 22,881 | 108,104 | 22,881 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,217 | 21,994 | 107,217 | 21,994 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,293 | 98,095 | 61,097.67 | 32,698.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,691 | 186,216 | 271,691 | 186,216 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 593,322 | 507,620 | 22,820.08 | 19,523.85 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 564,061 | 478,580 | 28,203.05 | 23,929 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 509,468 | 423,868 | 33,964.53 | 28,257.87 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 296,633,301 | 296,548,061 | 2,966.33 | 2,965.48 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 199,833,613 | 199,748,373 | 1,998.34 | 1,997.48 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 562,760 | 477,020 | 562,760 | 477,020 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 154,439 | 69,199 | 154,439 | 69,199 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 614,714 | 529,592 | 19,209.81 | 16,549.75 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 107,895 | 22,655 | 107,895 | 22,655 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 659,824 | 574,702 | 20,619.50 | 17,959.44 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,981 | 21,741 | 106,981 | 21,741 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 391,992 | 306,252 | 391,992 | 306,252 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,908,703 | 3,823,081 | 122,146.97 | 119,471.28 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 839,430 | 753,690 | 839,430 | 753,690 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 301,333,042 | 301,247,802 | 3,013.33 | 3,012.48 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 320,635 | 235,395 | 10,019.84 | 7,356.09 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 296,633,379 | 296,548,139 | 2,966.33 | 2,965.48 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 294,533,160 | 294,447,920 | 2,945.33 | 2,944.48 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 143,666 | 58,426 | 143,666 | 58,426 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 109,530 | 24,294 | 109,530 | 24,294 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,798 | 21,562 | 106,798 | 21,562 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 406,117 | 318,506 | 406,117 | 318,506 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 322,173 | 236,803 | 10,067.91 | 7,400.09 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 532,364 | 446,994 | 16,636.38 | 13,968.56 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 11,054,851,558 | 11,038,044,728 | 110,548.52 | 110,380.45 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,532,538 | 2,447,298 | 9,892.73 | 9,559.76 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,687 | 19,461 | 104,687 | 19,461 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,140 | 341,770 | 13,348.12 | 10,680.31 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 391,279 | 305,539 | 391,279 | 305,539 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 838,717 | 752,977 | 838,717 | 752,977 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 607,190 | 521,950 | 18,974.69 | 16,310.94 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 615,376 | 530,006 | 19,230.50 | 16,562.69 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 792,917 | 707,177 | 792,917 | 707,177 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 142,378 | 56,638 | 142,378 | 56,638 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 562,747 | 477,007 | 562,747 | 477,007 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 849,099 | 763,359 | 849,099 | 763,359 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 803,675 | 717,935 | 803,675 | 717,935 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,664 | 20,924 | 106,664 | 20,924 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 298,232,625 | 298,147,385 | 2,982.33 | 2,981.47 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 294,532,844 | 294,447,604 | 2,945.33 | 2,944.48 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 199,833,773 | 199,748,533 | 1,998.34 | 1,997.49 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 199,233,137 | 199,147,897 | 1,992.33 | 1,991.48 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,554,952 | 1,469,087 | 48,592.25 | 45,908.97 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 311,880 | 225,984 | 311,880 | 225,984 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 199,136 | 113,240 | 199,136 | 113,240 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,311 | 10,421 | 95,311 | 10,421 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,020,737 | 2,935,101 | 30,207.37 | 29,351.01 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,099,200 | 1,013,335 | 34,350 | 31,666.72 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 197,020 | 111,124 | 197,020 | 111,124 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 197,020 | 111,124 | 197,020 | 111,124 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,649 | 13,753 | 99,649 | 13,753 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,403 | 13,507 | 99,403 | 13,507 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 197,255 | 111,359 | 197,255 | 111,359 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 107,359 | 22,085 | 107,359 | 22,085 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 101,823 | 16,549 | 101,823 | 16,549 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 273,240 | 187,966 | 2,732.40 | 1,879.66 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 216,385 | 131,111 | 2,163.85 | 1,311.11 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 211,310 | 126,036 | 2,113.10 | 1,260.36 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 635,831 | 550,557 | 6,358.31 | 5,505.57 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 195,606 | 110,332 | 1,956.06 | 1,103.32 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 111,615 | 26,341 | 111,615 | 26,341 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 100,298 | 15,024 | 100,298 | 15,024 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 140,995 | 55,866 | 140,995 | 55,866 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,229,596 | 3,143,845 | 100,924.88 | 98,245.16 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,024,209 | 938,313 | 1,024,209 | 938,313 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,021,301 | 935,405 | 1,021,301 | 935,405 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 95,431 | 10,541 | 95,431 | 10,541 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 95,437 | 10,547 | 95,437 | 10,547 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 550,723,283 | 549,008,045 | 55,072.33 | 54,900.80 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 5,126,086 | 5,040,335 | 160,190.19 | 157,510.47 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 933,395 | 847,499 | 933,395 | 847,499 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 933,395 | 847,499 | 933,395 | 847,499 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,658 | 93,762 | 179,658 | 93,762 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,412 | 93,516 | 179,412 | 93,516 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 933,275 | 847,379 | 933,275 | 847,379 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 794,751 | 709,477 | 794,751 | 709,477 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 181,819 | 96,545 | 181,819 | 96,545 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 21,754,042 | 21,668,768 | 2,175.40 | 2,166.88 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 13,933,728 | 13,848,454 | 1,393.37 | 1,384.85 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 14,281,783 | 14,196,509 | 1,428.18 | 1,419.65 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 55,940,894 | 55,855,620 | 5,594.09 | 5,585.56 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 12,174,051 | 12,088,777 | 1,217.41 | 1,208.88 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 877,580 | 792,306 | 877,580 | 792,306 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 180,294 | 95,020 | 180,294 | 95,020 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 895,690 | 810,297 | 895,690 | 810,297 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,682,480 | 3,596,729 | 115,077.50 | 112,397.78 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,568,785 | 1,482,889 | 1,568,785 | 1,482,889 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,409 | 1,105,513 | 1,191,409 | 1,105,513 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,431 | 10,541 | 95,431 | 10,541 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,437 | 10,547 | 95,437 | 10,547 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,960,089,684 | 8,943,279,112 | 89,600.90 | 89,432.79 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,431,136 | 22,345,385 | 700,973 | 698,293.28 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,710,547 | 2,624,651 | 2,710,547 | 2,624,651 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,710,547 | 2,624,651 | 2,710,547 | 2,624,651 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 179,827 | 93,931 | 179,827 | 93,931 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 179,802 | 93,906 | 179,802 | 93,906 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,709,243 | 2,623,347 | 2,709,243 | 2,623,347 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 788,540 | 703,266 | 788,540 | 703,266 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 181,929 | 96,655 | 181,929 | 96,655 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 214,793,333 | 214,708,059 | 2,147.93 | 2,147.08 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 137,220,944 | 137,135,670 | 1,372.21 | 1,371.36 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 140,708,530 | 140,623,256 | 1,407.09 | 1,406.23 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 557,556,552 | 557,471,278 | 5,575.57 | 5,574.71 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 119,686,054 | 119,600,780 | 1,196.86 | 1,196.01 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,148,881 | 2,063,607 | 2,148,881 | 2,063,607 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 180,435 | 95,161 | 180,435 | 95,161 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 980,770 | 895,641 | 980,770 | 895,641 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,572,477 | 1,486,276 | 49,139.91 | 46,446.12 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 473,635 | 387,416 | 473,635 | 387,416 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 363,128 | 276,909 | 363,128 | 276,909 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 96,101 | 10,989 | 96,101 | 10,989 |
| rtree | stable | 100 | len | 1 / call | 1 | 96,107 | 10,995 | 96,107 | 10,995 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,231,668 | 3,145,691 | 32,316.68 | 31,456.91 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,301,153 | 1,214,952 | 40,661.03 | 37,967.25 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 361,135 | 274,882 | 361,135 | 274,882 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 361,135 | 274,882 | 361,135 | 274,882 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 182,891 | 96,672 | 182,891 | 96,672 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 182,446 | 96,193 | 182,446 | 96,193 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 361,661 | 275,442 | 361,661 | 275,442 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 191,435 | 105,804 | 191,435 | 105,804 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 184,938 | 99,307 | 184,938 | 99,307 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 370,441 | 284,810 | 3,704.41 | 2,848.10 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 310,748 | 225,117 | 3,107.48 | 2,251.17 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 306,381 | 220,750 | 3,063.81 | 2,207.50 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 773,906 | 688,275 | 7,739.06 | 6,882.75 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 292,104 | 206,473 | 2,921.04 | 2,064.73 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 196,125 | 110,494 | 196,125 | 110,494 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 183,413 | 97,782 | 183,413 | 97,782 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 228,806 | 143,320 | 228,806 | 143,320 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,453,385 | 3,367,288 | 107,918.28 | 105,227.75 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,109,599 | 1,023,481 | 1,109,599 | 1,023,481 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,106,299 | 1,020,181 | 1,106,299 | 1,020,181 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 96,335 | 11,109 | 96,335 | 11,109 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 96,341 | 11,115 | 96,341 | 11,115 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 569,604,537 | 567,881,791 | 56,960.45 | 56,788.18 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,278,406 | 5,192,309 | 164,950.19 | 162,259.66 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 939,191 | 852,928 | 939,191 | 852,928 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 939,191 | 852,928 | 939,191 | 852,928 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 182,679 | 96,561 | 182,679 | 96,561 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 182,475 | 96,212 | 182,475 | 96,212 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 939,395 | 853,277 | 939,395 | 853,277 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 488,298 | 402,657 | 488,298 | 402,657 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 184,950 | 99,309 | 184,950 | 99,309 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 23,646,445 | 23,560,804 | 2,364.64 | 2,356.08 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 16,215,664 | 16,130,023 | 1,621.57 | 1,613.00 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 16,288,614 | 16,202,973 | 1,628.86 | 1,620.30 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 61,954,553 | 61,868,912 | 6,195.46 | 6,186.89 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 14,162,299 | 14,076,658 | 1,416.23 | 1,407.67 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 651,959 | 566,318 | 651,959 | 566,318 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 183,425 | 97,784 | 183,425 | 97,784 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 514,279 | 428,804 | 514,279 | 428,804 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,898,042 | 3,811,945 | 121,813.81 | 119,123.28 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,730,967 | 1,644,849 | 1,730,967 | 1,644,849 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,276,332 | 1,190,214 | 1,276,332 | 1,190,214 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,335 | 11,109 | 96,335 | 11,109 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,341 | 11,115 | 96,341 | 11,115 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,233,293,410 | 9,216,401,480 | 92,332.93 | 92,164.01 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,873,789 | 19,787,692 | 621,055.91 | 618,365.38 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,248,371 | 2,162,108 | 2,248,371 | 2,162,108 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,248,371 | 2,162,108 | 2,248,371 | 2,162,108 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 182,854 | 96,736 | 182,854 | 96,736 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 182,871 | 96,608 | 182,871 | 96,608 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,249,736 | 2,163,618 | 2,249,736 | 2,163,618 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 561,081 | 475,440 | 561,081 | 475,440 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 185,066 | 99,425 | 185,066 | 99,425 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 233,737,586 | 233,651,945 | 2,337.38 | 2,336.52 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 159,848,308 | 159,762,667 | 1,598.48 | 1,597.63 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 160,506,985 | 160,421,344 | 1,605.07 | 1,604.21 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 617,728,601 | 617,642,960 | 6,177.29 | 6,176.43 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 139,452,386 | 139,366,745 | 1,394.52 | 1,393.67 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,617,314 | 1,531,673 | 1,617,314 | 1,531,673 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 183,572 | 97,931 | 183,572 | 97,931 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 677,205 | 591,730 | 677,205 | 591,730 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 110,120 | 24,846 | 110,120 | 24,846 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 162,494 | 77,220 | 1,624.94 | 772.20 |
| set | retained | 100 | any-first | 1 / keys | 1 | 110,102 | 24,828 | 110,102 | 24,828 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 162,474 | 77,200 | 1,624.74 | 772 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,086,923 | 1,001,149 | 10,869.23 | 10,011.49 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 569,485 | 483,711 | 17,796.41 | 15,115.97 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,659 | 6,269 | 91,659 | 6,269 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 294,631 | 209,388 | 9,207.22 | 6,543.38 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 382,867 | 297,624 | 11,964.59 | 9,300.75 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,976,992 | 4,889,346 | 49,769.92 | 48,893.46 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,809,338 | 4,723,575 | 48,093.38 | 47,235.75 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,622,725 | 2,534,965 | 26,227.25 | 25,349.65 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,991,293 | 2,905,519 | 29,912.93 | 29,055.19 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,376,578 | 1,290,949 | 43,018.06 | 40,342.16 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,828,324 | 1,742,695 | 57,135.12 | 54,459.22 |
| set | retained | 100 | find-first | 1 / keys | 1 | 110,068 | 24,794 | 110,068 | 24,794 |
| set | retained | 100 | find-last | 100 / keys | 1 | 162,155 | 76,881 | 1,621.55 | 768.81 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 162,243 | 76,969 | 1,622.43 | 769.69 |
| set | retained | 100 | first | 1 / call | 1 | 110,469 | 25,195 | 110,469 | 25,195 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 161,478 | 76,204 | 1,614.78 | 762.04 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 162,169 | 76,895 | 1,621.69 | 768.95 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,793,128 | 4,705,455 | 47,931.28 | 47,054.55 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 294,440 | 209,197 | 9,201.25 | 6,537.41 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 382,260 | 297,017 | 11,945.62 | 9,281.78 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,358,618 | 1,272,875 | 42,456.81 | 39,777.34 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,810,641 | 1,724,898 | 56,582.53 | 53,903.06 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 212,943 | 127,169 | 212,943 | 127,169 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,633,980 | 2,546,220 | 26,339.80 | 25,462.20 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,939,233 | 2,853,459 | 29,392.33 | 28,534.59 |
| set | retained | 100 | is-empty | 1 / call | 1 | 95,307 | 10,417 | 95,307 | 10,417 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 120,882 | 35,608 | 4,835.28 | 1,424.32 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 163,355 | 78,081 | 1,633.55 | 780.81 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 124,010 | 38,736 | 3,875.31 | 1,210.50 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 131,509 | 46,235 | 4,109.66 | 1,444.84 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 170,160 | 84,886 | 1,701.60 | 848.86 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 126,604 | 41,330 | 3,956.38 | 1,291.56 |
| set | retained | 100 | last | 1 / call | 1 | 114,251 | 28,977 | 114,251 | 28,977 |
| set | retained | 100 | len | 1 / call | 1 | 95,316 | 10,426 | 95,316 | 10,426 |
| set | retained | 100 | new-empty | 1 / call | 1 | 255,638 | 168,363 | 255,638 | 168,363 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,326,258 | 2,240,484 | 72,695.56 | 70,015.12 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,322,593 | 2,236,819 | 72,581.03 | 69,900.59 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,537,882 | 4,452,285 | 45,378.82 | 44,522.85 |
| set | retained | 100 | range-empty | 1 / call | 1 | 110,117 | 24,843 | 110,117 | 24,843 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 135,896 | 50,622 | 4,246.75 | 1,581.94 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 141,773 | 56,499 | 4,430.41 | 1,765.59 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 135,460 | 50,186 | 4,233.12 | 1,568.31 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 141,987 | 56,713 | 4,437.09 | 1,772.28 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 707,941 | 622,198 | 22,123.16 | 19,443.69 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,318,358 | 2,232,615 | 72,448.69 | 69,769.22 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,488,179 | 3,402,405 | 34,881.79 | 34,024.05 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 707,417 | 621,674 | 22,106.78 | 19,427.31 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,326,962 | 2,241,219 | 72,717.56 | 70,038.09 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,376,416 | 1,290,787 | 43,013 | 40,337.09 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,828,162 | 1,742,533 | 57,130.06 | 54,454.16 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 239,431 | 154,157 | 2,394.31 | 1,541.57 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 123,207 | 37,933 | 3,850.22 | 1,185.41 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 125,667 | 40,393 | 3,927.09 | 1,262.28 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,429,570 | 7,341,810 | 74,295.70 | 73,418.10 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,277,971 | 9,106,423 | 46,389.86 | 45,532.11 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 191,141 | 105,867 | 191,141 | 105,867 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,692,334 | 6,607,060 | 669.23 | 660.71 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 191,123 | 105,849 | 191,123 | 105,849 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,692,314 | 6,607,040 | 669.23 | 660.70 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 126,266,730 | 125,409,001 | 12,626.67 | 12,540.90 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,103,569 | 1,017,795 | 34,486.53 | 31,806.09 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 91,779 | 6,389 | 91,779 | 6,389 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 492,510 | 407,381 | 15,390.94 | 12,730.66 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 769,904 | 684,775 | 24,059.50 | 21,399.22 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 503,597,695 | 503,510,022 | 50,359.77 | 50,351.00 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 509,041,733 | 508,184,004 | 50,904.17 | 50,818.40 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 257,074,642 | 256,986,882 | 25,707.46 | 25,698.69 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 324,448,001 | 323,590,261 | 32,444.80 | 32,359.03 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,692,455 | 1,606,681 | 52,889.22 | 50,208.78 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,277,491 | 2,191,717 | 71,171.59 | 68,491.16 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 191,089 | 105,815 | 191,089 | 105,815 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,672,195 | 6,586,921 | 667.22 | 658.69 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,672,283 | 6,587,009 | 667.23 | 658.70 |
| set | retained | 10,000 | first | 1 / call | 1 | 191,490 | 106,216 | 191,490 | 106,216 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,661,498 | 6,576,224 | 666.15 | 657.62 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,721,589 | 6,636,315 | 672.16 | 663.63 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 495,023,268 | 494,935,595 | 49,502.33 | 49,493.56 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 492,703 | 407,574 | 15,396.97 | 12,736.69 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 769,681 | 684,552 | 24,052.53 | 21,392.25 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,696,032 | 1,610,403 | 53,001 | 50,325.09 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,266,228 | 2,180,599 | 70,819.62 | 68,143.72 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 546,284 | 460,510 | 546,284 | 460,510 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 256,990,030 | 256,902,270 | 25,699.00 | 25,690.23 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 327,036,093 | 326,178,353 | 32,703.61 | 32,617.84 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 95,427 | 10,537 | 95,427 | 10,537 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 456,416 | 371,142 | 14,263 | 11,598.19 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,782,175 | 6,696,901 | 678.22 | 669.69 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 285,330 | 200,056 | 8,916.56 | 6,251.75 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 487,383 | 402,109 | 15,230.72 | 12,565.91 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,102,193 | 7,016,919 | 710.22 | 701.69 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 478,461 | 393,187 | 14,951.91 | 12,287.09 |
| set | retained | 10,000 | last | 1 / call | 1 | 382,876 | 297,602 | 382,876 | 297,602 |
| set | retained | 10,000 | len | 1 / call | 1 | 95,436 | 10,546 | 95,436 | 10,546 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 255,638 | 168,363 | 255,638 | 168,363 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,572,443 | 2,486,669 | 80,388.84 | 77,708.41 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,663,532 | 2,577,758 | 83,235.38 | 80,554.94 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 494,355,179 | 492,640,721 | 49,435.52 | 49,264.07 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 356,037 | 270,763 | 356,037 | 270,763 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 456,131 | 370,857 | 14,254.09 | 11,589.28 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 482,837 | 397,563 | 15,088.66 | 12,423.84 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 455,741 | 370,467 | 14,241.91 | 11,577.09 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 482,397 | 397,123 | 15,074.91 | 12,410.09 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,242,210 | 1,156,581 | 38,819.06 | 36,143.16 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,572,679 | 2,487,050 | 80,396.22 | 77,720.31 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 449,215,356 | 448,357,627 | 44,921.54 | 44,835.76 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,241,782 | 1,156,153 | 38,805.69 | 36,129.78 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,581,283 | 2,495,654 | 80,665.09 | 77,989.19 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,732,508 | 1,646,734 | 54,140.88 | 51,460.44 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,287,436 | 2,201,662 | 71,482.38 | 68,801.94 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,411,951 | 14,326,677 | 1,441.20 | 1,432.67 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 284,527 | 199,253 | 8,891.47 | 6,226.66 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 477,302 | 392,028 | 14,915.69 | 12,250.88 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 762,546,172 | 762,458,412 | 76,254.62 | 76,245.84 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 952,267,978 | 950,552,498 | 47,613.40 | 47,527.62 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 194,338 | 109,064 | 194,338 | 109,064 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,575,918 | 65,490,644 | 655.76 | 654.91 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 194,320 | 109,046 | 194,320 | 109,046 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,575,898 | 65,490,624 | 655.76 | 654.91 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,051,977,789 | 2,043,571,948 | 20,519.78 | 20,435.72 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,198,588 | 1,112,814 | 37,455.88 | 34,775.44 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 91,779 | 6,389 | 91,779 | 6,389 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 537,452 | 452,323 | 16,795.38 | 14,135.09 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 763,472 | 678,343 | 23,858.50 | 21,198.22 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,156,294,563 | 5,156,206,907 | 51,562.95 | 51,562.07 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,357,840,269 | 5,349,434,428 | 53,578.40 | 53,494.34 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,606,580,529 | 2,606,492,769 | 26,065.81 | 26,064.93 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,517,362,039 | 3,508,956,187 | 35,173.62 | 35,089.56 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,089,350 | 2,003,576 | 65,292.19 | 62,611.75 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,440,666 | 2,354,892 | 76,270.81 | 73,590.38 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 194,286 | 109,012 | 194,286 | 109,012 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,375,779 | 65,290,505 | 653.76 | 652.91 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,375,867 | 65,290,593 | 653.76 | 652.91 |
| set | retained | 100,000 | first | 1 / call | 1 | 194,687 | 109,413 | 194,687 | 109,413 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,275,082 | 65,189,808 | 652.75 | 651.90 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,875,173 | 65,789,899 | 658.75 | 657.90 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,994,928,040 | 4,994,840,367 | 49,949.28 | 49,948.40 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 537,645 | 452,516 | 16,801.41 | 14,141.12 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 763,249 | 678,120 | 23,851.53 | 21,191.25 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,094,517 | 2,008,888 | 65,453.66 | 62,777.75 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,432,224 | 2,346,595 | 76,007 | 73,331.09 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 545,246 | 459,472 | 545,246 | 459,472 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,606,180,204 | 2,606,092,444 | 26,061.80 | 26,060.92 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,555,947,127 | 3,547,541,275 | 35,559.47 | 35,475.41 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 95,427 | 10,537 | 95,427 | 10,537 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 532,928 | 447,654 | 16,654 | 13,989.19 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,475,759 | 66,390,485 | 664.76 | 663.90 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 368,946 | 283,672 | 11,529.56 | 8,864.75 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 498,912 | 413,638 | 15,591 | 12,926.19 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,653,023 | 69,567,749 | 696.53 | 695.68 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 501,826 | 416,552 | 15,682.06 | 13,017.25 |
| set | retained | 100,000 | last | 1 / call | 1 | 402,837 | 317,563 | 402,837 | 317,563 |
| set | retained | 100,000 | len | 1 / call | 1 | 95,436 | 10,546 | 95,436 | 10,546 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 255,638 | 168,363 | 255,638 | 168,363 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,783,274 | 2,697,500 | 86,977.31 | 84,296.88 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,287,770 | 3,201,996 | 102,742.81 | 100,062.38 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,056,328,821 | 6,039,525,893 | 60,563.29 | 60,395.26 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 355,705 | 270,431 | 355,705 | 270,431 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 539,923 | 454,649 | 16,872.59 | 14,207.78 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 587,988 | 502,714 | 18,374.62 | 15,709.81 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 539,459 | 454,185 | 16,858.09 | 14,193.28 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 587,607 | 502,333 | 18,362.72 | 15,697.91 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,221,506 | 1,135,877 | 38,172.06 | 35,496.16 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,788,033 | 2,702,404 | 87,126.03 | 84,450.12 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,112,602,232 | 5,104,196,391 | 51,126.02 | 51,041.96 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,221,078 | 1,135,449 | 38,158.69 | 35,482.78 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,796,621 | 2,710,992 | 87,394.41 | 84,718.50 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,132,795 | 2,047,021 | 66,649.84 | 63,969.41 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,456,227 | 2,370,453 | 76,757.09 | 74,076.66 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,775,535 | 142,690,261 | 1,427.76 | 1,426.90 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 368,143 | 282,869 | 11,504.47 | 8,839.66 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 500,667 | 415,393 | 15,645.84 | 12,981.03 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,706,315,467 | 7,706,227,707 | 77,063.15 | 77,062.28 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,811,663,420 | 9,794,851,716 | 49,058.32 | 48,974.26 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 199,661 | 114,048 | 199,661 | 114,048 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 255,171 | 169,558 | 2,551.71 | 1,695.58 |
| set | stable | 100 | any-first | 1 / keys | 1 | 199,643 | 114,030 | 199,643 | 114,030 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 255,151 | 169,538 | 2,551.51 | 1,695.38 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 1,337,422 | 1,251,309 | 13,374.22 | 12,513.09 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 781,628 | 695,515 | 24,425.88 | 21,734.84 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 92,666 | 7,054 | 92,666 | 7,054 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 603,925 | 518,332 | 18,872.66 | 16,197.88 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 692,161 | 606,568 | 21,630.03 | 18,955.25 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,454,301 | 5,366,294 | 54,543.01 | 53,662.94 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,296,418 | 5,210,305 | 52,964.18 | 52,103.05 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,937,748 | 2,849,627 | 29,377.48 | 28,496.27 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,009,090 | 3,922,977 | 40,090.90 | 39,229.77 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,762,308 | 1,676,329 | 55,072.12 | 52,385.28 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,052,526 | 1,966,547 | 64,141.44 | 61,454.59 |
| set | stable | 100 | find-first | 1 / keys | 1 | 199,609 | 113,996 | 199,609 | 113,996 |
| set | stable | 100 | find-last | 100 / keys | 1 | 254,832 | 169,219 | 2,548.32 | 1,692.19 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 254,920 | 169,307 | 2,549.20 | 1,693.07 |
| set | stable | 100 | first | 1 / call | 1 | 200,010 | 114,397 | 200,010 | 114,397 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 254,155 | 168,542 | 2,541.55 | 1,685.42 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 254,846 | 169,233 | 2,548.46 | 1,692.33 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,259,206 | 5,171,194 | 52,592.06 | 51,711.94 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 603,734 | 518,141 | 18,866.69 | 16,191.91 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 691,554 | 605,961 | 21,611.06 | 18,936.28 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,744,348 | 1,658,255 | 54,510.88 | 51,820.47 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,034,843 | 1,948,750 | 63,588.84 | 60,898.44 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 382,547 | 296,434 | 382,547 | 296,434 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,949,003 | 2,860,882 | 29,490.03 | 28,608.82 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,957,030 | 3,870,917 | 39,570.30 | 38,709.17 |
| set | stable | 100 | is-empty | 1 / call | 1 | 96,130 | 11,018 | 96,130 | 11,018 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 211,207 | 125,594 | 8,448.28 | 5,023.76 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 256,032 | 170,419 | 2,560.32 | 1,704.19 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 214,335 | 128,722 | 6,697.97 | 4,022.56 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 221,834 | 136,221 | 6,932.31 | 4,256.91 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 262,837 | 177,224 | 2,628.37 | 1,772.24 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 216,929 | 131,316 | 6,779.03 | 4,103.62 |
| set | stable | 100 | last | 1 / call | 1 | 203,792 | 118,179 | 203,792 | 118,179 |
| set | stable | 100 | len | 1 / call | 1 | 96,139 | 11,027 | 96,139 | 11,027 |
| set | stable | 100 | new-empty | 1 / call | 1 | 409,135 | 321,638 | 409,135 | 321,638 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,807,215 | 2,721,102 | 87,725.47 | 85,034.44 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,802,218 | 2,716,105 | 87,569.31 | 84,878.28 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,169,476 | 5,083,529 | 51,694.76 | 50,835.29 |
| set | stable | 100 | range-empty | 1 / call | 1 | 199,658 | 114,045 | 199,658 | 114,045 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 227,005 | 141,392 | 7,093.91 | 4,418.50 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 232,878 | 147,265 | 7,277.44 | 4,602.03 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 226,565 | 140,952 | 7,080.16 | 4,404.75 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 233,092 | 147,479 | 7,284.12 | 4,608.72 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 91,936 | 6,824 | 91,936 | 6,824 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,016,647 | 930,554 | 31,770.22 | 29,079.81 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,799,588 | 2,713,495 | 87,487.12 | 84,796.72 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,134,360 | 4,048,247 | 41,343.60 | 40,482.47 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,016,123 | 930,030 | 31,753.84 | 29,063.44 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,808,192 | 2,722,099 | 87,756 | 85,065.59 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,762,146 | 1,676,167 | 55,067.06 | 52,380.22 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,052,364 | 1,966,385 | 64,136.38 | 61,449.53 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 332,108 | 246,495 | 3,321.08 | 2,464.95 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 213,532 | 127,919 | 6,672.88 | 3,997.47 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 215,992 | 130,379 | 6,749.75 | 4,074.34 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,448,135 | 8,360,014 | 84,481.35 | 83,600.14 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,656,746 | 10,484,520 | 53,283.73 | 52,422.60 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 204,404 | 118,791 | 204,404 | 118,791 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,126,637 | 7,041,024 | 712.66 | 704.10 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 204,386 | 118,773 | 204,386 | 118,773 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,126,617 | 7,041,004 | 712.66 | 704.10 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 142,757,424 | 141,896,294 | 14,275.74 | 14,189.63 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,347,558 | 1,261,445 | 42,111.19 | 39,420.16 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 93,011 | 7,285 | 93,011 | 7,285 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 913,392 | 827,913 | 28,543.50 | 25,872.28 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,190,786 | 1,105,307 | 37,212.06 | 34,540.84 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 601,687,204 | 601,599,192 | 60,168.72 | 60,159.92 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 606,005,002 | 605,143,872 | 60,600.50 | 60,514.39 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 302,911,996 | 302,823,875 | 30,291.20 | 30,282.39 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 474,245,441 | 473,384,311 | 47,424.54 | 47,338.43 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,189,762 | 2,103,649 | 68,430.06 | 65,739.03 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 2,777,087 | 2,690,974 | 86,783.97 | 84,092.94 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 204,352 | 118,739 | 204,352 | 118,739 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,106,498 | 7,020,885 | 710.65 | 702.09 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,106,586 | 7,020,973 | 710.66 | 702.10 |
| set | stable | 10,000 | first | 1 / call | 1 | 204,753 | 119,140 | 204,753 | 119,140 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,095,801 | 7,010,188 | 709.58 | 701.02 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,155,892 | 7,070,279 | 715.59 | 707.03 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 592,666,357 | 592,578,345 | 59,266.64 | 59,257.83 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 913,585 | 828,106 | 28,549.53 | 25,878.31 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,190,563 | 1,105,084 | 37,205.09 | 34,533.88 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,193,350 | 2,107,371 | 68,542.19 | 65,855.34 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 2,765,835 | 2,679,856 | 86,432.34 | 83,745.50 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 479,610 | 393,497 | 479,610 | 393,497 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 302,825,160 | 302,737,039 | 30,282.52 | 30,273.70 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 476,838,889 | 475,977,759 | 47,683.89 | 47,597.78 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 96,475 | 11,249 | 96,475 | 11,249 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 231,247 | 145,634 | 7,226.47 | 4,551.06 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,216,478 | 7,130,865 | 721.65 | 713.09 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 219,377 | 133,764 | 6,855.53 | 4,180.12 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 262,214 | 176,601 | 8,194.19 | 5,518.78 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,561,832 | 7,476,219 | 756.18 | 747.62 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 252,508 | 166,895 | 7,890.88 | 5,215.47 |
| set | stable | 10,000 | last | 1 / call | 1 | 236,139 | 150,526 | 236,139 | 150,526 |
| set | stable | 10,000 | len | 1 / call | 1 | 96,484 | 11,258 | 96,484 | 11,258 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 409,135 | 321,524 | 409,135 | 321,524 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,135,844 | 3,049,731 | 97,995.12 | 95,304.09 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,227,438 | 3,141,325 | 100,857.44 | 98,166.41 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 591,871,070 | 590,152,120 | 59,187.11 | 59,015.21 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 209,300 | 123,687 | 209,300 | 123,687 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 230,962 | 145,349 | 7,217.56 | 4,542.16 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 257,434 | 171,821 | 8,044.81 | 5,369.41 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 230,338 | 144,725 | 7,198.06 | 4,522.66 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 256,994 | 171,381 | 8,031.06 | 5,355.66 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 92,161 | 6,935 | 92,161 | 6,935 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,662,504 | 1,576,525 | 51,953.25 | 49,266.41 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,136,091 | 3,050,112 | 98,002.84 | 95,316 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 526,516,137 | 525,655,007 | 52,651.61 | 52,565.50 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,662,076 | 1,576,097 | 51,939.88 | 49,253.03 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,144,695 | 3,058,716 | 98,271.72 | 95,584.88 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,229,815 | 2,143,702 | 69,681.72 | 66,990.69 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,787,032 | 2,700,919 | 87,094.75 | 84,403.72 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,846,254 | 14,760,641 | 1,484.63 | 1,476.06 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 218,574 | 132,961 | 6,830.44 | 4,155.03 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 251,349 | 165,736 | 7,854.66 | 5,179.25 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 913,678,523 | 913,590,402 | 91,367.85 | 91,359.04 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,155,457,705 | 1,153,735,445 | 57,772.89 | 57,686.77 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 207,601 | 121,988 | 207,601 | 121,988 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,145,437 | 69,059,824 | 691.45 | 690.60 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 207,583 | 121,970 | 207,583 | 121,970 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,145,417 | 69,059,804 | 691.45 | 690.60 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,230,499,902 | 2,222,060,828 | 22,305.00 | 22,220.61 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,407,205 | 1,321,092 | 43,975.16 | 41,284.12 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 93,011 | 7,285 | 93,011 | 7,285 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,038,334 | 952,855 | 32,447.94 | 29,776.72 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,184,354 | 1,098,875 | 37,011.06 | 34,339.84 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,203,293,587 | 6,203,205,570 | 62,032.94 | 62,032.06 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,148,608,031 | 6,140,168,957 | 61,486.08 | 61,401.69 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,130,635,908 | 3,130,547,787 | 31,306.36 | 31,305.48 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,835,330,474 | 4,826,891,400 | 48,353.30 | 48,268.91 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,586,657 | 2,500,544 | 80,833.03 | 78,142 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,940,262 | 2,854,149 | 91,883.19 | 89,192.16 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 207,549 | 121,936 | 207,549 | 121,936 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,945,298 | 68,859,685 | 689.45 | 688.60 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,945,386 | 68,859,773 | 689.45 | 688.60 |
| set | stable | 100,000 | first | 1 / call | 1 | 207,950 | 122,337 | 207,950 | 122,337 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,844,601 | 68,758,988 | 688.45 | 687.59 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,444,692 | 69,359,079 | 694.45 | 693.59 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,037,767,668 | 6,037,679,656 | 60,377.68 | 60,376.80 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,038,527 | 953,048 | 32,453.97 | 29,782.75 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,184,131 | 1,098,652 | 37,004.09 | 34,332.88 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,591,835 | 2,505,856 | 80,994.84 | 78,308 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,931,831 | 2,845,852 | 91,619.72 | 88,932.88 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 478,572 | 392,459 | 478,572 | 392,459 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,130,266,889 | 3,130,178,768 | 31,302.67 | 31,301.79 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,873,766,194 | 4,865,327,120 | 48,737.66 | 48,653.27 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 96,475 | 11,249 | 96,475 | 11,249 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 227,759 | 142,146 | 7,117.47 | 4,442.06 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,045,278 | 69,959,665 | 700.45 | 699.60 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 222,993 | 137,380 | 6,968.53 | 4,293.12 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 272,226 | 186,613 | 8,507.06 | 5,831.66 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,494,171 | 73,408,558 | 734.94 | 734.09 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 275,140 | 189,527 | 8,598.12 | 5,922.72 |
| set | stable | 100,000 | last | 1 / call | 1 | 255,367 | 169,754 | 255,367 | 169,754 |
| set | stable | 100,000 | len | 1 / call | 1 | 96,484 | 11,258 | 96,484 | 11,258 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 409,135 | 321,524 | 409,135 | 321,524 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,332,205 | 3,246,092 | 104,131.41 | 101,440.38 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,881,383 | 3,795,270 | 121,293.22 | 118,602.19 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,126,419,388 | 7,109,573,248 | 71,264.19 | 71,095.73 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 208,968 | 123,355 | 208,968 | 123,355 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 234,754 | 149,141 | 7,336.06 | 4,660.66 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 281,126 | 195,513 | 8,785.19 | 6,109.78 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 234,056 | 148,443 | 7,314.25 | 4,638.84 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 280,703 | 195,090 | 8,771.97 | 6,096.56 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 92,161 | 6,935 | 92,161 | 6,935 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,641,800 | 1,555,821 | 51,306.25 | 48,619.41 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,336,975 | 3,250,996 | 104,280.47 | 101,593.62 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,896,521,834 | 5,888,082,760 | 58,965.22 | 58,880.83 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,641,372 | 1,555,393 | 51,292.88 | 48,606.03 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,345,563 | 3,259,584 | 104,548.84 | 101,862 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,630,102 | 2,543,989 | 82,190.69 | 79,499.66 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,955,823 | 2,869,710 | 92,369.47 | 89,678.44 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,345,054 | 146,259,441 | 1,463.45 | 1,462.59 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 222,190 | 136,577 | 6,943.44 | 4,268.03 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 273,981 | 188,368 | 8,561.91 | 5,886.50 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 9,335,028,556 | 9,334,940,435 | 93,350.29 | 93,349.40 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,711,792,041 | 11,694,913,893 | 58,558.96 | 58,474.57 |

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
- Archived raw-file SHA-256: `36c5737601b58cb4a3c3b773723c9018d09c69ef7205d0a5d95581f77ee4568e` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,030,533 | `8bde96d3e134c6836426bc25a37647aa688d9e61d033429c4696b9dcdfcced05` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,030,578 | `9c6a8d31747251741ce91af0d391d5906e058800f9ad4e760fd120af1f0d49a7` |
| [blob-retained](artifacts/blob-retained.wasm) | 982,973 | `70707e6ab162508dc07185844a538dd68d09c2d0556e1383bba3261271e3f174` |
| [blob-stable](artifacts/blob-stable.wasm) | 982,997 | `c93a4256e4306b00064b9b37b0739d7a295a3df121f1836aeed421c82065de01` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,026,058 | `e329d4d941fecabb2bf2c861ce0a05161a877b3908ce9e524cc7cc8e047e326b` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,026,111 | `f98569c6ae854b55172234cd4f2f1cf1e60b349c51dac2a7800eded06d1b9185` |
| [cell-retained](artifacts/cell-retained.wasm) | 981,915 | `0f82ea9887f858227201ae33973f4343e83a3ee30bf9d0c21e3cc0f2dd8541fc` |
| [cell-stable](artifacts/cell-stable.wasm) | 981,960 | `a26d9cfb5ea782b79cda1da4e7f06ad504873fbe482863fd372f61b2ebf7a29a` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,030,272 | `3c3b4d63e583675137dcd18dea699a072b7326ed8fd5bb0da42fb206bd383187` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,030,317 | `c1a79420dd3309dcc381d43624d01ab93cdde83fe492babfd824efe48fd7ddf2` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,087,339 | `7ecaba9d08b54505bcc4532302c571437a78ebed83a6015a5efddafb756892c6` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,087,392 | `aa39fcb88fbca75ab4aeafa4ae94e1812199f46cac35c358faefa20c9fbd58ad` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,069,753 | `364cdc987357ff97911c6eef9317109e52a055ae8baa004b436e503ea6e5433a` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,069,806 | `27404d8c5ff8dc870ec40ff6743094bfc2d764746d7053b3fe5c7388d36aef5c` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,027,058 | `a54033e5a1673bbe386934fdef41a7495bc553aae056c1c28166e59acaab3de3` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,027,103 | `18ec9cfd72ed70beec02b64dd3e1872aa291dbed631da2098cf95f4e0c1b9a19` |
| [map-retained](artifacts/map-retained.wasm) | 1,250,369 | `c1220d8660c4b36d965cd8ea8ef138efa7901b9400e3b180b2bb4a86c73680bd` |
| [map-stable](artifacts/map-stable.wasm) | 1,249,375 | `65b3361b8dbec44f3483d9743410cc634a3c4b0ca8175e946f4e4f9a49e8a483` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,085,582 | `a080fc606c8457b3dfbf56cfb08a68c6f8f9b21fcc0a042d95c07c99a396b8cf` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,085,637 | `0d208a4763db3070906b4b4fde97428e71fb6516517236b7a7c54a7e3b98f485` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,078,562 | `285651870373e6f7a2313ff418d1e09a8cd4bd85e7a4109403b49d9b90d0840f` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,078,615 | `43075520de0db79b893bbb47398ac502b8adc1c5fc76525149f49d69e0f1197c` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,008,784 | `af2357852e5740a8e658ab34a9bd3db51ee059d0cd1497aebdb561ecb1516cd9` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,008,808 | `fed2d4b057bae8442d01e5c174c5982e8d81fb3b0d86d956ca51caa5d5d04737` |
| [set-retained](artifacts/set-retained.wasm) | 1,176,547 | `96f9366fa5bf87680111c41b569c4bbbd0ab5053245968c71f26eb7bdc8b2a1b` |
| [set-stable](artifacts/set-stable.wasm) | 1,176,619 | `15ca724120e2bb819bab2407bbf6ff28139d58c660c19e9e17551f834fc4a0e0` |
