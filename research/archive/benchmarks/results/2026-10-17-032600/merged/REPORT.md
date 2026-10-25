# cdk-rsx collection API benchmark — 2026-10-17 03:32:12 UTC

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 324,202 | 238,684 | 10,131.31 | 7,458.88 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 179,245 | 93,727 | 179,245 | 93,727 |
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
| append-log | retained | 100 | populate | 100 / entry | 1 | 659,553 | 574,155 | 6,595.53 | 5,741.55 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 219,294 | 133,776 | 2,192.94 | 1,337.76 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,471 | 102,953 | 5,889.72 | 3,217.28 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 94,941 | 10,051 | 94,941 | 10,051 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 101,889 | 16,999 | 3,184.03 | 531.22 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,452 | 13,562 | 12,306.50 | 1,695.25 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 485,489 | 399,971 | 15,171.53 | 12,499.09 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 349,218 | 263,700 | 349,218 | 263,700 |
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
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,636,635 | 50,928,797 | 5,263.66 | 5,092.88 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 275,795 | 190,277 | 1,077.32 | 743.27 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,452 | 105,934 | 5,982.88 | 3,310.44 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 94,941 | 10,051 | 94,941 | 10,051 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,164 | 97,274 | 5,692.62 | 3,039.81 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,452 | 93,562 | 22,306.50 | 11,695.25 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 645,889 | 560,371 | 20,184.03 | 17,511.59 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 339,245 | 253,727 | 339,245 | 253,727 |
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
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 556,458,400 | 539,721,922 | 5,564.58 | 5,397.22 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 359,171 | 273,653 | 1,403.01 | 1,068.96 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 271,874 | 186,356 | 8,496.06 | 5,823.62 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 94,941 | 10,051 | 94,941 | 10,051 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,085 | 177,195 | 8,190.16 | 5,537.34 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,452 | 93,562 | 22,306.50 | 11,695.25 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,287 | 392,547 | 14,946.47 | 12,267.09 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 340,007 | 254,267 | 340,007 | 254,267 |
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
| append-log | stable | 100 | populate | 100 / entry | 1 | 794,629 | 709,009 | 7,946.29 | 7,090.09 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 375,937 | 290,197 | 3,759.37 | 2,901.97 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,297 | 262,557 | 10,884.28 | 8,204.91 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 95,886 | 10,660 | 95,886 | 10,660 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,402 | 99,182 | 5,762.56 | 3,099.44 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,240 | 94,027 | 22,405 | 11,753.38 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 639,442 | 553,702 | 19,982.56 | 17,303.19 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 508,782 | 423,042 | 508,782 | 423,042 |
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
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,738,610 | 51,026,332 | 5,273.86 | 5,102.63 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 427,337 | 341,597 | 1,669.29 | 1,334.36 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 350,778 | 265,038 | 10,961.81 | 8,282.44 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 95,886 | 10,660 | 95,886 | 10,660 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,114 | 178,888 | 8,253.56 | 5,590.25 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,355 | 94,243 | 22,419.38 | 11,780.38 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 639,754 | 554,014 | 19,992.31 | 17,312.94 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 420,007 | 334,267 | 420,007 | 334,267 |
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
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 565,514,407 | 548,734,417 | 5,655.14 | 5,487.34 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 510,009 | 424,269 | 1,992.22 | 1,657.30 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,112 | 345,372 | 13,472.25 | 10,792.88 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 95,886 | 10,660 | 95,886 | 10,660 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 263,883 | 178,657 | 8,246.34 | 5,583.03 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,355 | 94,243 | 22,419.38 | 11,780.38 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,907 | 97,502 | 182,907 | 97,502 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 391,998 | 306,328 | 24.50 | 19.15 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 93,913 | 8,871 | 93,913 | 8,871 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 95,026 | 10,211 | 95,026 | 10,211 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 119,404 | 34,216 | 1,194.04 | 342.16 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 107,500 | 22,312 | 1,075 | 223.12 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 103,496 | 18,308 | 1,617.12 | 286.06 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 96,577 | 11,762 | 96,577 | 11,762 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 104,235 | 19,036 | 2,084.70 | 380.72 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 95,397 | 10,582 | 95,397 | 10,582 |
| blob | retained | 100 | finish | 1 / call | 1 | 175,337 | 90,295 | 175,337 | 90,295 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 93,877 | 8,835 | 93,877 | 8,835 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 95,301 | 10,486 | 95,301 | 10,486 |
| blob | retained | 100 | len | 1 / call | 1 | 95,309 | 10,494 | 95,309 | 10,494 |
| blob | retained | 100 | populate | 100 / byte | 1 | 381,665 | 296,150 | 3,816.65 | 2,961.50 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 103,007 | 17,819 | 6,437.94 | 1,113.69 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 95,706 | 10,891 | 95,706 | 10,891 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 103,447 | 18,259 | 1,616.36 | 285.30 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 103,903 | 18,715 | 1,039.03 | 187.15 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 103,385 | 18,197 | 2,067.70 | 363.94 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 96,375 | 11,560 | 96,375 | 11,560 |
| blob | retained | 100 | stats | 1 / call | 1 | 95,234 | 10,419 | 95,234 | 10,419 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 343,386 | 257,733 | 343,386 | 257,733 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 391,981 | 306,328 | 24.50 | 19.15 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 94,409 | 9,113 | 94,409 | 9,113 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 95,522 | 10,453 | 95,522 | 10,453 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,347 | 213,159 | 29.83 | 21.32 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,651 | 210,463 | 29.57 | 21.05 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 103,485 | 18,297 | 1,616.95 | 285.89 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 96,577 | 11,762 | 96,577 | 11,762 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 104,974 | 19,786 | 820.11 | 154.58 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 95,397 | 10,582 | 95,397 | 10,582 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 175,833 | 90,537 | 175,833 | 90,537 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 93,877 | 8,835 | 93,877 | 8,835 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 95,301 | 10,486 | 95,301 | 10,486 |
| blob | retained | 10,000 | len | 1 / call | 1 | 95,309 | 10,494 | 95,309 | 10,494 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 391,699 | 305,919 | 39.17 | 30.59 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 182,996 | 97,808 | 11,437.25 | 6,113 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 95,706 | 10,891 | 95,706 | 10,891 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 103,436 | 18,248 | 1,616.19 | 285.12 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 297,514 | 212,208 | 29.75 | 21.22 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 104,172 | 18,984 | 813.84 | 148.31 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 96,366 | 11,551 | 96,366 | 11,551 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 95,234 | 10,419 | 95,234 | 10,419 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,422 | 257,753 | 343,422 | 257,753 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 392,017 | 306,348 | 24.50 | 19.15 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 94,409 | 9,113 | 94,409 | 9,113 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 95,522 | 10,453 | 95,522 | 10,453 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,333,629 | 1,248,186 | 13.34 | 12.48 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,465,113 | 1,379,670 | 14.65 | 13.80 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 103,974 | 18,531 | 1,624.59 | 289.55 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,069 | 12,000 | 97,069 | 12,000 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,252 | 99,809 | 1,447.28 | 779.76 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 95,884 | 10,815 | 95,884 | 10,815 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,833 | 90,537 | 175,833 | 90,537 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 94,373 | 9,077 | 94,373 | 9,077 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 95,775 | 10,706 | 95,775 | 10,706 |
| blob | retained | 100,000 | len | 1 / call | 1 | 95,783 | 10,714 | 95,783 | 10,714 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,193,918 | 2,593,496 | 31.94 | 25.93 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,609 | 105,166 | 1,489.13 | 821.61 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 96,194 | 11,125 | 96,194 | 11,125 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 103,925 | 18,482 | 1,623.83 | 288.78 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,781,632 | 1,696,189 | 17.82 | 16.96 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 184,675 | 99,232 | 1,442.77 | 775.25 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 96,875 | 11,806 | 96,875 | 11,806 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 95,708 | 10,639 | 95,708 | 10,639 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,494 | 257,753 | 343,494 | 257,753 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,282 | 465,390 | 34.46 | 29.09 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 175,081 | 89,703 | 175,081 | 89,703 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 95,772 | 10,735 | 95,772 | 10,735 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 199,878 | 114,354 | 1,998.78 | 1,143.54 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 187,974 | 102,450 | 1,879.74 | 1,024.50 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 183,970 | 98,446 | 2,874.53 | 1,538.22 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 97,612 | 12,461 | 97,612 | 12,461 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 184,709 | 99,174 | 3,694.18 | 1,983.48 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 96,432 | 11,281 | 96,432 | 11,281 |
| blob | stable | 100 | finish | 1 / call | 1 | 256,505 | 171,127 | 256,505 | 171,127 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 174,820 | 89,556 | 174,820 | 89,556 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 96,336 | 11,185 | 96,336 | 11,185 |
| blob | stable | 100 | len | 1 / call | 1 | 96,344 | 11,193 | 96,344 | 11,193 |
| blob | stable | 100 | populate | 100 / byte | 1 | 375,403 | 289,424 | 3,754.03 | 2,894.24 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,250 | 97,732 | 11,453.12 | 6,108.25 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 96,741 | 11,590 | 96,741 | 11,590 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 183,921 | 98,397 | 2,873.77 | 1,537.45 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 184,371 | 98,739 | 1,843.71 | 987.39 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 183,628 | 98,110 | 3,672.56 | 1,962.20 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 97,410 | 12,259 | 97,410 | 12,259 |
| blob | stable | 100 | stats | 1 / call | 1 | 96,269 | 11,118 | 96,269 | 11,118 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 343,748 | 257,873 | 343,748 | 257,873 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 551,265 | 465,390 | 34.45 | 29.09 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 175,352 | 89,834 | 175,352 | 89,834 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 96,493 | 11,088 | 96,493 | 11,088 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,821 | 213,297 | 29.88 | 21.33 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,651 | 210,127 | 29.57 | 21.01 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 183,959 | 98,435 | 2,874.36 | 1,538.05 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 97,612 | 12,461 | 97,612 | 12,461 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,448 | 99,924 | 1,448.81 | 780.66 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 96,432 | 11,281 | 96,432 | 11,281 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 256,776 | 171,258 | 256,776 | 171,258 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 174,820 | 89,556 | 174,820 | 89,556 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 96,336 | 11,185 | 96,336 | 11,185 |
| blob | stable | 10,000 | len | 1 / call | 1 | 96,344 | 11,193 | 96,344 | 11,193 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 385,423 | 299,307 | 38.54 | 29.93 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,239 | 97,721 | 11,452.44 | 6,107.56 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 96,741 | 11,590 | 96,741 | 11,590 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 183,910 | 98,386 | 2,873.59 | 1,537.28 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 297,988 | 212,346 | 29.80 | 21.23 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 184,415 | 98,897 | 1,440.74 | 772.63 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 97,401 | 12,250 | 97,401 | 12,250 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 96,269 | 11,118 | 96,269 | 11,118 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,784 | 337,893 | 423,784 | 337,893 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,453 | 628,562 | 44.65 | 39.29 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 175,352 | 89,834 | 175,352 | 89,834 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 96,493 | 11,088 | 96,493 | 11,088 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,411,705 | 1,325,939 | 14.12 | 13.26 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,537,501 | 1,451,735 | 15.38 | 14.52 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 184,444 | 98,678 | 2,881.94 | 1,541.84 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,875 | 12,575 | 97,875 | 12,575 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 265,501 | 179,827 | 2,074.23 | 1,404.90 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 96,690 | 11,390 | 96,690 | 11,390 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 256,776 | 171,258 | 256,776 | 171,258 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 175,312 | 89,785 | 175,312 | 89,785 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 96,705 | 11,414 | 96,705 | 11,414 |
| blob | stable | 100,000 | len | 1 / call | 1 | 96,713 | 11,422 | 96,713 | 11,422 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,971,722 | 3,369,404 | 39.72 | 33.69 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,712 | 104,933 | 1,489.94 | 819.79 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 97,219 | 11,833 | 97,219 | 11,833 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 184,389 | 98,629 | 2,881.08 | 1,541.08 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,859,708 | 1,773,942 | 18.60 | 17.74 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 265,177 | 179,398 | 2,071.70 | 1,401.55 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 97,681 | 12,381 | 97,681 | 12,381 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 96,638 | 11,347 | 96,638 | 11,347 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 95,223 | 10,333 | 95,223 | 10,333 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 175,881 | 90,491 | 175,881 | 90,491 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 183,880 | 98,637 | 5,746.25 | 3,082.41 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 99,278 | 14,004 | 99,278 | 14,004 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 171,340 | 86,097 | 5,354.38 | 2,690.53 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,544,472 | 9,458,955 | 2,330.19 | 2,309.32 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 98,894 | 13,620 | 98,894 | 13,620 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 175,059 | 89,430 | 5,470.59 | 2,794.69 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 316,595 | 230,966 | 9,893.59 | 7,217.69 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 180,626 | 94,863 | 180,626 | 94,863 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 98,702 | 12,928 | 98,702 | 12,928 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 180,625 | 94,851 | 180,625 | 94,851 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 95,218 | 10,328 | 95,218 | 10,328 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 257,601 | 170,326 | 257,601 | 170,326 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 655,679 | 569,936 | 6,556.79 | 5,699.36 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 257,698 | 170,423 | 257,698 | 170,423 |
| bloom-filter | retained | 10,000 | capacity | 1 / calls | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| bloom-filter | retained | 10,000 | clear | 1 / calls | 1 | 175,881 | 90,491 | 175,881 | 90,491 |
| bloom-filter | retained | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 184,037 | 98,908 | 5,751.16 | 3,090.88 |
| bloom-filter | retained | 10,000 | contains_hit_single | 1 / queries | 1 | 99,278 | 14,004 | 99,278 | 14,004 |
| bloom-filter | retained | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 171,623 | 86,494 | 5,363.22 | 2,702.94 |
| bloom-filter | retained | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,628,834 | 9,543,317 | 2,350.79 | 2,329.91 |
| bloom-filter | retained | 10,000 | contains_miss_single | 1 / absent queries | 1 | 98,831 | 13,557 | 98,831 | 13,557 |
| bloom-filter | retained | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 175,263 | 89,489 | 5,476.97 | 2,796.53 |
| bloom-filter | retained | 10,000 | extend_new32 | 32 / insertions | 1 | 316,799 | 231,025 | 9,899.97 | 7,219.53 |
| bloom-filter | retained | 10,000 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 10,000 | insert_after_clear | 1 / insertions | 1 | 180,635 | 94,872 | 180,635 | 94,872 |
| bloom-filter | retained | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 98,702 | 12,928 | 98,702 | 12,928 |
| bloom-filter | retained | 10,000 | insert_new_single | 1 / insertions | 1 | 180,625 | 94,851 | 180,625 | 94,851 |
| bloom-filter | retained | 10,000 | is_empty_cleared | 1 / calls | 1 | 95,329 | 10,439 | 95,329 | 10,439 |
| bloom-filter | retained | 10,000 | is_empty_populated | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 10,000 | new_empty | 1 / calls | 1 | 417,601 | 330,326 | 417,601 | 330,326 |
| bloom-filter | retained | 10,000 | populate | 10,000 / insertion | 20 | 51,282,570 | 49,567,644 | 5,128.26 | 4,956.76 |
| bloom-filter | retained | 10,000 | with_config | 1 / calls | 1 | 417,698 | 330,423 | 417,698 | 330,423 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 175,881 | 90,491 | 175,881 | 90,491 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 434,053 | 348,924 | 13,564.16 | 10,903.88 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 179,591 | 94,317 | 179,591 | 94,317 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 421,324 | 336,195 | 13,166.38 | 10,506.09 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 11,081,154 | 10,995,637 | 2,705.36 | 2,684.48 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,144 | 93,870 | 179,144 | 93,870 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 425,215 | 339,441 | 13,287.97 | 10,607.53 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 806,751 | 720,977 | 25,210.97 | 22,530.53 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 340,946 | 255,183 | 340,946 | 255,183 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,013 | 93,239 | 179,013 | 93,239 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 340,936 | 255,162 | 340,936 | 255,162 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 95,329 | 10,439 | 95,329 | 10,439 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 249,977 | 162,702 | 249,977 | 162,702 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 605,040,653 | 588,234,094 | 6,050.41 | 5,882.34 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 250,074 | 162,799 | 250,074 | 162,799 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 96,274 | 11,048 | 96,274 | 11,048 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 256,828 | 171,216 | 256,828 | 171,216 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 260,206 | 174,627 | 8,131.44 | 5,457.09 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 179,996 | 94,386 | 179,996 | 94,386 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 247,666 | 162,087 | 7,739.56 | 5,065.22 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,925,433 | 8,839,580 | 2,179.06 | 2,158.10 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 179,612 | 94,002 | 179,612 | 94,002 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 250,394 | 164,543 | 7,824.81 | 5,141.97 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 468,954 | 383,103 | 14,654.81 | 11,971.97 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 96,322 | 11,096 | 96,322 | 11,096 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,147 | 255,162 | 341,147 | 255,162 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,316 | 93,320 | 179,316 | 93,320 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,146 | 255,150 | 341,146 | 255,150 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 96,389 | 11,163 | 96,389 | 11,163 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 96,269 | 11,043 | 96,269 | 11,043 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 409,170 | 321,673 | 409,170 | 321,673 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 789,988 | 703,909 | 7,899.88 | 7,039.09 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 409,267 | 321,770 | 409,267 | 321,770 |
| bloom-filter | stable | 10,000 | capacity | 1 / calls | 1 | 96,394 | 11,168 | 96,394 | 11,168 |
| bloom-filter | stable | 10,000 | clear | 1 / calls | 1 | 256,828 | 171,216 | 256,828 | 171,216 |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 259,942 | 174,477 | 8,123.19 | 5,452.41 |
| bloom-filter | stable | 10,000 | contains_hit_single | 1 / queries | 1 | 179,996 | 94,386 | 179,996 | 94,386 |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 247,528 | 162,063 | 7,735.25 | 5,064.47 |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,928,973 | 8,843,120 | 2,179.93 | 2,158.96 |
| bloom-filter | stable | 10,000 | contains_miss_single | 1 / absent queries | 1 | 179,549 | 93,939 | 179,549 | 93,939 |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 250,576 | 164,580 | 7,830.50 | 5,143.12 |
| bloom-filter | stable | 10,000 | extend_new32 | 32 / insertions | 1 | 469,136 | 383,140 | 14,660.50 | 11,973.12 |
| bloom-filter | stable | 10,000 | info | 1 / calls | 1 | 96,322 | 11,096 | 96,322 | 11,096 |
| bloom-filter | stable | 10,000 | insert_after_clear | 1 / insertions | 1 | 341,156 | 255,171 | 341,156 | 255,171 |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 179,316 | 93,320 | 179,316 | 93,320 |
| bloom-filter | stable | 10,000 | insert_new_single | 1 / insertions | 1 | 341,146 | 255,150 | 341,146 | 255,150 |
| bloom-filter | stable | 10,000 | is_empty_cleared | 1 / calls | 1 | 96,151 | 11,030 | 96,151 | 11,030 |
| bloom-filter | stable | 10,000 | is_empty_populated | 1 / calls | 1 | 96,389 | 11,163 | 96,389 | 11,163 |
| bloom-filter | stable | 10,000 | new_empty | 1 / calls | 1 | 409,170 | 321,673 | 409,170 | 321,673 |
| bloom-filter | stable | 10,000 | populate | 10,000 / insertion | 20 | 48,636,217 | 46,916,623 | 4,863.62 | 4,691.66 |
| bloom-filter | stable | 10,000 | with_config | 1 / calls | 1 | 409,267 | 321,770 | 409,267 | 321,770 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 96,394 | 11,168 | 96,394 | 11,168 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 256,828 | 171,216 | 256,828 | 171,216 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 427,142 | 341,677 | 13,348.19 | 10,677.41 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 180,221 | 94,611 | 180,221 | 94,611 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 494,413 | 408,948 | 15,450.41 | 12,779.62 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,100,845 | 10,014,992 | 2,466.03 | 2,445.07 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,774 | 94,164 | 179,774 | 94,164 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 417,712 | 331,716 | 13,053.50 | 10,366.12 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,272 | 870,276 | 29,883.50 | 27,196.12 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 96,322 | 11,096 | 96,322 | 11,096 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,379 | 335,394 | 421,379 | 335,394 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,539 | 93,543 | 179,539 | 93,543 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,369 | 335,373 | 421,369 | 335,373 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 96,151 | 11,030 | 96,151 | 11,030 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 96,389 | 11,163 | 96,389 | 11,163 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 409,170 | 321,673 | 409,170 | 321,673 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 601,124,920 | 584,274,507 | 6,011.25 | 5,842.75 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 409,267 | 321,770 | 409,267 | 321,770 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,674 | 98,861 | 1,846.74 | 988.61 |
| cell | retained | 100 | get | 100 / byte | 1 | 99,938 | 14,678 | 999.38 | 146.78 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,646 | 101,125 | 186,646 | 101,125 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 201,821 | 116,018 | 201,821 | 116,018 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 185,001 | 99,198 | 185,001 | 99,198 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 181,880 | 96,430 | 181,880 | 96,430 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 198,141 | 112,338 | 198,141 | 112,338 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 181,196 | 95,406 | 181,196 | 95,406 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,826 | 96,013 | 181,826 | 96,013 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 474,986 | 389,173 | 47.50 | 38.92 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 278,572 | 193,312 | 27.86 | 19.33 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 373,692 | 288,171 | 373,692 | 288,171 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 474,184 | 388,106 | 474,184 | 388,106 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 473,260 | 387,182 | 473,260 | 387,182 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 181,880 | 96,430 | 181,880 | 96,430 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 371,511 | 285,433 | 371,511 | 285,433 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 370,587 | 284,509 | 370,587 | 284,509 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 196,319 | 110,241 | 196,319 | 110,241 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,307,486 | 2,221,673 | 23.07 | 22.22 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,418,572 | 1,333,312 | 14.19 | 13.33 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,222,922 | 1,137,401 | 1,222,922 | 1,137,401 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,604,184 | 2,518,106 | 2,604,184 | 2,518,106 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,603,260 | 2,517,182 | 2,603,260 | 2,517,182 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 341,880 | 256,430 | 341,880 | 256,430 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,281,511 | 1,195,433 | 1,281,511 | 1,195,433 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,587 | 1,194,509 | 1,280,587 | 1,194,509 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 971,319 | 885,241 | 971,319 | 885,241 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,802 | 260,666 | 3,468.02 | 2,606.66 |
| cell | stable | 100 | get | 100 / byte | 1 | 181,694 | 96,098 | 1,816.94 | 960.98 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,412 | 262,555 | 348,412 | 262,555 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 364,548 | 278,529 | 364,548 | 278,529 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,358 | 261,219 | 347,358 | 261,219 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 344,552 | 258,880 | 344,552 | 258,880 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 359,211 | 273,186 | 359,211 | 273,186 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,884 | 255,872 | 341,884 | 255,872 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,514 | 256,479 | 342,514 | 256,479 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 656,968 | 570,805 | 65.70 | 57.08 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 380,643 | 295,033 | 38.06 | 29.50 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 533,384 | 447,527 | 533,384 | 447,527 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 816,122 | 729,854 | 816,122 | 729,854 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 815,198 | 728,930 | 815,198 | 728,930 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 342,254 | 256,582 | 342,254 | 256,582 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 532,424 | 446,010 | 532,424 | 446,010 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 531,500 | 445,086 | 531,500 | 445,086 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 357,232 | 270,818 | 357,232 | 270,818 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,909,468 | 2,823,305 | 29.09 | 28.23 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,020,643 | 1,935,033 | 20.21 | 19.35 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,622 | 1,294,765 | 1,380,622 | 1,294,765 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,046,122 | 2,959,854 | 3,046,122 | 2,959,854 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,045,198 | 2,958,930 | 3,045,198 | 2,958,930 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,254 | 416,582 | 502,254 | 416,582 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,362,424 | 1,276,010 | 1,362,424 | 1,276,010 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,361,500 | 1,275,086 | 1,361,500 | 1,275,086 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 1,052,232 | 965,818 | 1,052,232 | 965,818 |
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
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,287 | 228,816 | 9,821.47 | 7,150.50 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,720 | 93,249 | 178,720 | 93,249 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,381 | 237,910 | 10,105.66 | 7,434.69 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100 | populate | 100 / entry | 1 | 640,076 | 554,860 | 6,400.76 | 5,548.60 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,610 | 232,139 | 9,925.31 | 7,254.34 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 178,401 | 92,930 | 178,401 | 92,930 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,996 | 246,525 | 10,374.88 | 7,703.91 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,480 | 17,590 | 3,202.50 | 549.69 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,044 | 14,154 | 12,380.50 | 1,769.25 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 219,481 | 134,010 | 2,194.81 | 1,340.10 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,428 | 102,957 | 5,888.38 | 3,217.41 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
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
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 476,130 | 390,659 | 14,879.06 | 12,208.09 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,840 | 173,369 | 258,840 | 173,369 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 326,573 | 241,102 | 10,205.41 | 7,534.44 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,171,652 | 49,465,002 | 5,117.17 | 4,946.50 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 478,016 | 392,545 | 14,938 | 12,267.03 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 348,374 | 262,903 | 348,374 | 262,903 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 492,402 | 406,931 | 15,387.56 | 12,716.59 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,755 | 97,865 | 5,711.09 | 3,058.28 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,044 | 94,154 | 22,380.50 | 11,769.25 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 276,662 | 191,191 | 1,080.71 | 746.84 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,409 | 105,938 | 5,981.53 | 3,310.56 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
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
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,552 | 551,081 | 19,892.25 | 17,221.28 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,840 | 173,369 | 258,840 | 173,369 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,995 | 321,524 | 12,718.59 | 10,047.62 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,890,372 | 525,164,234 | 5,418.90 | 5,251.64 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 638,416 | 552,945 | 19,950.50 | 17,279.53 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 338,401 | 252,930 | 338,401 | 252,930 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,802 | 487,331 | 17,900.06 | 15,229.09 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,677 | 177,787 | 8,208.66 | 5,555.84 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,044 | 94,154 | 22,380.50 | 11,769.25 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 360,038 | 274,567 | 1,406.40 | 1,072.53 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,831 | 186,360 | 8,494.72 | 5,823.75 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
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
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,713 | 389,020 | 14,834.78 | 12,156.88 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,679 | 173,986 | 259,679 | 173,986 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,924 | 395,231 | 15,028.88 | 12,350.97 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,108 | 689,670 | 7,751.08 | 6,896.70 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,651 | 385,958 | 14,739.09 | 12,061.19 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 339,163 | 253,470 | 339,163 | 253,470 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,154 | 397,461 | 15,098.56 | 12,420.66 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,993 | 99,773 | 5,781.03 | 3,117.91 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,832 | 94,619 | 22,479 | 11,827.38 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 376,124 | 290,431 | 3,761.24 | 2,904.31 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,254 | 262,561 | 10,882.94 | 8,205.03 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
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
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 636,380 | 550,687 | 19,886.88 | 17,208.97 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,799 | 174,106 | 259,799 | 174,106 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 483,616 | 397,923 | 15,113 | 12,435.09 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,273,579 | 49,562,489 | 5,127.36 | 4,956.25 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 631,969 | 546,276 | 19,749.03 | 17,071.12 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 507,938 | 422,245 | 507,938 | 422,245 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 643,472 | 557,779 | 20,108.50 | 17,430.59 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,705 | 179,479 | 8,272.03 | 5,608.72 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,947 | 94,835 | 22,493.38 | 11,854.38 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 428,204 | 342,511 | 1,672.67 | 1,337.93 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 350,735 | 265,042 | 10,960.47 | 8,282.56 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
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
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 716,714 | 631,021 | 22,397.31 | 19,719.41 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,799 | 174,106 | 259,799 | 174,106 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 563,950 | 478,257 | 17,623.44 | 14,945.53 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 550,946,320 | 534,176,670 | 5,509.46 | 5,341.77 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,281 | 546,588 | 19,758.78 | 17,080.88 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 419,163 | 333,470 | 419,163 | 333,470 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,784 | 558,091 | 20,118.25 | 17,440.34 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,475 | 179,249 | 8,264.84 | 5,601.53 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,947 | 94,835 | 22,493.38 | 11,854.38 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 510,876 | 425,183 | 1,995.61 | 1,660.87 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,069 | 345,376 | 13,470.91 | 10,793 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 110,334 | 25,060 | 110,334 | 25,060 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 383,001 | 297,727 | 383,001 | 297,727 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 383,053 | 297,779 | 383,053 | 297,779 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 122,342 | 37,068 | 122,342 | 37,068 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,923,105 | 2,837,331 | 29,231.05 | 28,373.31 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,093,116 | 1,007,342 | 34,159.88 | 31,479.44 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,935 | 14,661 | 99,935 | 14,661 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 99,087 | 13,813 | 99,087 | 13,813 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 344,557 | 259,283 | 3,445.57 | 2,592.83 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 383,655 | 298,381 | 3,836.55 | 2,983.81 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,379 | 103,605 | 189,379 | 103,605 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,400 | 16,626 | 102,400 | 16,626 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 639,816 | 554,187 | 19,994.25 | 17,318.34 |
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
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 188,128 | 102,354 | 188,128 | 102,354 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 743,010 | 657,267 | 23,219.06 | 20,539.59 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,401 | 112,627 | 198,401 | 112,627 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,262 | 113,488 | 199,262 | 113,488 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,265 | 10,375 | 95,265 | 10,375 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 384,447 | 299,173 | 3,844.47 | 2,991.73 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 219,435 | 134,062 | 6,857.34 | 4,189.44 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 345,267 | 259,993 | 3,452.67 | 2,599.93 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 344,379 | 259,105 | 3,443.79 | 2,591.05 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,272 | 10,382 | 95,272 | 10,382 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,495 | 160,220 | 247,495 | 160,220 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,081,226 | 1,995,035 | 20,812.26 | 19,950.35 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,414 | 101,640 | 187,414 | 101,640 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 197,687 | 111,913 | 197,687 | 111,913 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,040 | 105,266 | 191,040 | 105,266 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,263 | 16,489 | 102,263 | 16,489 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 189,389 | 103,615 | 189,389 | 103,615 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,434 | 16,660 | 102,434 | 16,660 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,495 | 102,721 | 188,495 | 102,721 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 198,392 | 112,618 | 198,392 | 112,618 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,377 | 105,603 | 191,377 | 105,603 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,219 | 16,445 | 102,219 | 16,445 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 639,592 | 553,963 | 19,987.25 | 17,311.34 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 384,250 | 298,976 | 3,842.50 | 2,989.76 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 344,049 | 258,775 | 3,440.49 | 2,587.75 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 189,015 | 103,241 | 189,015 | 103,241 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 198,897 | 113,123 | 198,897 | 113,123 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 384,065 | 298,791 | 3,840.65 | 2,987.91 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 383,040 | 297,766 | 3,830.40 | 2,977.66 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 525,398 | 440,124 | 525,398 | 440,124 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 35,868,913 | 35,783,639 | 35,868,913 | 35,783,639 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 35,878,865 | 35,793,591 | 35,878,865 | 35,793,591 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 23,327,649 | 23,242,375 | 23,327,649 | 23,242,375 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 482,367,034 | 481,509,305 | 48,236.70 | 48,150.93 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,524,901 | 4,439,127 | 141,403.16 | 138,722.72 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 340,723 | 255,449 | 340,723 | 255,449 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 260,085 | 174,811 | 260,085 | 174,811 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 32,207,570 | 32,122,296 | 3,220.76 | 3,212.23 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 36,117,568 | 36,032,294 | 3,611.76 | 3,603.23 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 511,992 | 426,218 | 511,992 | 426,218 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 266,130 | 180,356 | 266,130 | 180,356 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,194,804 | 4,108,672 | 131,087.62 | 128,396 |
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
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 510,741 | 424,967 | 510,741 | 424,967 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,615,994 | 4,530,008 | 144,249.81 | 141,562.75 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,906 | 516,132 | 601,906 | 516,132 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 602,193 | 516,419 | 602,193 | 516,419 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,385 | 10,495 | 95,385 | 10,495 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 36,157,339 | 36,072,065 | 3,615.73 | 3,607.21 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,683,991 | 1,598,862 | 52,624.72 | 49,964.44 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 32,207,659 | 32,122,385 | 3,220.77 | 3,212.24 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 32,157,892 | 32,072,618 | 3,215.79 | 3,207.26 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 95,392 | 10,502 | 95,392 | 10,502 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 732,997 | 645,722 | 732,997 | 645,722 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 292,188,662 | 290,464,109 | 29,218.87 | 29,046.41 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 510,027 | 424,253 | 510,027 | 424,253 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 601,192 | 515,418 | 601,192 | 515,418 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 691,405 | 605,631 | 691,405 | 605,631 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,993 | 180,219 | 265,993 | 180,219 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 512,002 | 426,228 | 512,002 | 426,228 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 266,164 | 180,390 | 266,164 | 180,390 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 511,108 | 425,334 | 511,108 | 425,334 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 601,897 | 516,123 | 601,897 | 516,123 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 691,742 | 605,968 | 691,742 | 605,968 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,949 | 180,175 | 265,949 | 180,175 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,193,334 | 4,107,234 | 131,041.69 | 128,351.06 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 36,137,342 | 36,052,068 | 3,613.73 | 3,605.21 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 32,157,562 | 32,072,288 | 3,215.76 | 3,207.23 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 511,628 | 425,854 | 511,628 | 425,854 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 602,402 | 516,628 | 602,402 | 516,628 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 36,117,357 | 36,032,083 | 3,611.74 | 3,603.21 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 36,057,553 | 35,972,279 | 3,605.76 | 3,597.23 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 440,466 | 355,192 | 440,466 | 355,192 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,524,198 | 392,438,924 | 392,524,198 | 392,438,924 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,624,150 | 392,538,876 | 392,624,150 | 392,538,876 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,157,748 | 125,072,474 | 125,157,748 | 125,072,474 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,037,360,064 | 11,028,954,223 | 110,373.60 | 110,289.54 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,809,106 | 6,723,332 | 212,784.56 | 210,104.12 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 421,222 | 335,948 | 421,222 | 335,948 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 340,500 | 255,226 | 340,500 | 255,226 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 355,923,150 | 355,837,876 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,023,148 | 394,937,874 | 3,950.23 | 3,949.38 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,550 | 508,776 | 594,550 | 508,776 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,795 | 262,021 | 347,795 | 262,021 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,493,714 | 8,407,582 | 265,428.56 | 262,736.94 |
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
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,299 | 507,525 | 593,299 | 507,525 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,558,753 | 7,472,767 | 236,211.03 | 233,523.97 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 684,058 | 598,284 | 684,058 | 598,284 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 833,016 | 746,784 | 833,016 | 746,784 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,385 | 10,495 | 95,385 | 10,495 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,422,624 | 395,337,350 | 3,954.23 | 3,953.37 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,732,152 | 2,646,758 | 85,379.75 | 82,711.19 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 355,922,944 | 355,837,670 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,423,472 | 355,338,198 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,392 | 10,502 | 95,392 | 10,502 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,360 | 480,085 | 567,360 | 480,085 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,320,569,485 | 6,303,666,766 | 63,205.69 | 63,036.67 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 592,585 | 506,811 | 592,585 | 506,811 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 683,344 | 597,570 | 683,344 | 597,570 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,876 | 591,102 | 676,876 | 591,102 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,658 | 261,884 | 347,658 | 261,884 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 594,560 | 508,786 | 594,560 | 508,786 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,829 | 262,055 | 347,829 | 262,055 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,666 | 507,892 | 593,666 | 507,892 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 684,049 | 598,275 | 684,049 | 598,275 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 677,213 | 591,439 | 677,213 | 591,439 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,614 | 261,840 | 347,614 | 261,840 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,496,307 | 8,410,207 | 265,509.59 | 262,818.97 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,222,627 | 395,137,353 | 3,952.23 | 3,951.37 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,423,142 | 355,337,868 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 594,186 | 508,412 | 594,186 | 508,412 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,556 | 598,782 | 684,556 | 598,782 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,022,642 | 394,937,368 | 3,950.23 | 3,949.37 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,423,133 | 394,337,859 | 3,944.23 | 3,943.38 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 194,348 | 108,738 | 194,348 | 108,738 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 529,768 | 444,158 | 529,768 | 444,158 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 529,820 | 444,210 | 529,820 | 444,210 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 209,206 | 123,596 | 209,206 | 123,596 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,353,339 | 3,267,229 | 33,533.39 | 32,672.29 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,341,468 | 1,255,358 | 41,920.88 | 39,229.94 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 183,494 | 97,998 | 183,494 | 97,998 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 182,510 | 97,014 | 182,510 | 97,014 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 480,895 | 395,285 | 4,808.95 | 3,952.85 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 530,393 | 444,783 | 5,303.93 | 4,447.83 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,089 | 266,979 | 353,089 | 266,979 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,963 | 99,853 | 185,963 | 99,853 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 833,198 | 747,233 | 26,037.44 | 23,351.03 |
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
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 909,708 | 823,629 | 28,428.38 | 25,738.41 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 360,883 | 274,773 | 360,883 | 274,773 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,795 | 275,685 | 361,795 | 275,685 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,249 | 11,023 | 96,249 | 11,023 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 531,214 | 445,604 | 5,312.14 | 4,456.04 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 322,749 | 237,030 | 10,085.91 | 7,407.19 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 481,634 | 396,024 | 4,816.34 | 3,960.24 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 480,717 | 395,107 | 4,807.17 | 3,951.07 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,256 | 11,030 | 96,256 | 11,030 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 400,966 | 313,469 | 400,966 | 313,469 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,105,346 | 2,018,825 | 21,053.46 | 20,188.25 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 351,020 | 264,910 | 351,020 | 264,910 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 360,169 | 274,059 | 360,169 | 274,059 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,160 | 268,050 | 354,160 | 268,050 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,826 | 99,716 | 185,826 | 99,716 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,099 | 266,989 | 353,099 | 266,989 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,997 | 99,887 | 185,997 | 99,887 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,205 | 266,095 | 352,205 | 266,095 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 360,874 | 274,764 | 360,874 | 274,764 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,601 | 268,491 | 354,601 | 268,491 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,782 | 99,672 | 185,782 | 99,672 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 832,912 | 746,947 | 26,028.50 | 23,342.09 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 531,017 | 445,407 | 5,310.17 | 4,454.07 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 480,387 | 394,777 | 4,803.87 | 3,947.77 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,725 | 266,615 | 352,725 | 266,615 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,379 | 275,269 | 361,379 | 275,269 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 530,832 | 445,222 | 5,308.32 | 4,452.22 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 529,778 | 444,168 | 5,297.78 | 4,441.68 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 450,997 | 365,501 | 450,997 | 365,501 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 44,211,271 | 44,125,775 | 44,211,271 | 44,125,775 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 44,221,223 | 44,135,727 | 44,221,223 | 44,135,727 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 28,517,703 | 28,432,207 | 28,517,703 | 28,432,207 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 531,559,645 | 530,699,716 | 53,155.96 | 53,069.97 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,125,138 | 5,039,142 | 160,160.56 | 157,473.19 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 185,538 | 99,897 | 185,538 | 99,897 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 184,764 | 99,123 | 184,764 | 99,123 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 39,512,534 | 39,426,924 | 3,951.25 | 3,942.69 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 44,462,532 | 44,376,922 | 4,446.25 | 4,437.69 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 436,228 | 350,232 | 436,228 | 350,232 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 190,444 | 104,448 | 190,444 | 104,448 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,495,368 | 4,408,890 | 140,480.25 | 137,777.81 |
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
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,333,016 | 4,246,652 | 135,406.75 | 132,707.88 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,914 | 518,918 | 604,914 | 518,918 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 605,426 | 519,430 | 605,426 | 519,430 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,369 | 11,143 | 96,369 | 11,143 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 44,499,931 | 44,414,321 | 4,449.99 | 4,441.43 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,876,242 | 1,790,491 | 58,632.56 | 55,952.84 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 39,510,251 | 39,424,641 | 3,951.03 | 3,942.46 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 39,462,856 | 39,377,246 | 3,946.29 | 3,937.72 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 96,376 | 11,150 | 96,376 | 11,150 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 400,966 | 313,469 | 400,966 | 313,469 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 302,961,640 | 301,229,787 | 30,296.16 | 30,122.98 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 434,384 | 348,274 | 434,384 | 348,274 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 604,425 | 518,315 | 604,425 | 518,315 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 696,433 | 610,437 | 696,433 | 610,437 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,307 | 104,311 | 190,307 | 104,311 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 436,238 | 350,242 | 436,238 | 350,242 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 190,478 | 104,482 | 190,478 | 104,482 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 435,344 | 349,348 | 435,344 | 349,348 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 604,905 | 518,909 | 604,905 | 518,909 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 696,906 | 610,910 | 696,906 | 610,910 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 190,263 | 104,267 | 190,263 | 104,267 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,483,984 | 4,397,651 | 140,124.50 | 137,426.59 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 44,479,934 | 44,394,324 | 4,447.99 | 4,439.43 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 39,462,526 | 39,376,916 | 3,946.25 | 3,937.69 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 435,864 | 349,868 | 435,864 | 349,868 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 605,410 | 519,414 | 605,410 | 519,414 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 44,459,949 | 44,374,339 | 4,445.99 | 4,437.43 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 44,402,517 | 44,316,907 | 4,440.25 | 4,431.69 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 284,705 | 199,209 | 284,705 | 199,209 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 486,317,907 | 486,232,411 | 486,317,907 | 486,232,411 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 486,417,859 | 486,332,363 | 486,417,859 | 486,332,363 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 148,743,621 | 148,658,125 | 148,743,621 | 148,658,125 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,664,110,476 | 11,655,682,899 | 116,641.10 | 116,556.83 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,289,477 | 7,203,481 | 227,796.16 | 225,108.78 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 186,525 | 100,884 | 186,525 | 100,884 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,667 | 100,026 | 185,667 | 100,026 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 439,349,724 | 439,264,114 | 4,393.50 | 4,392.64 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 488,849,722 | 488,764,112 | 4,888.50 | 4,887.64 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,087,340 | 6,000,862 | 190,229.38 | 187,526.94 |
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
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,731,022 | 6,644,658 | 210,344.44 | 207,645.56 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,779 | 681,783 | 767,779 | 681,783 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,439 | 982,974 | 1,069,439 | 982,974 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,369 | 11,143 | 96,369 | 11,143 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 489,216,567 | 489,130,957 | 4,892.17 | 4,891.31 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,684,890 | 2,599,274 | 83,902.81 | 81,227.31 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 439,316,887 | 439,231,277 | 4,393.17 | 4,392.31 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 438,850,046 | 438,764,436 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,376 | 11,150 | 96,376 | 11,150 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 400,966 | 313,469 | 400,966 | 313,469 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,460,523,445 | 6,443,550,132 | 64,605.23 | 64,435.50 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,651 | 351,541 | 437,651 | 351,541 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 767,290 | 681,180 | 767,290 | 681,180 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,911 | 594,915 | 680,911 | 594,915 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,460 | 106,464 | 192,460 | 106,464 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,505 | 353,509 | 439,505 | 353,509 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,631 | 106,635 | 192,631 | 106,635 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,611 | 352,615 | 438,611 | 352,615 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 767,770 | 681,774 | 767,770 | 681,774 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,352 | 595,356 | 681,352 | 595,356 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,416 | 106,420 | 192,416 | 106,420 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,081,591 | 5,995,258 | 190,049.72 | 187,351.81 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 489,016,570 | 488,930,960 | 4,890.17 | 4,889.31 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 438,849,716 | 438,764,106 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,131 | 353,135 | 439,131 | 353,135 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,277 | 682,281 | 768,277 | 682,281 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 488,816,585 | 488,730,975 | 4,888.17 | 4,887.31 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 488,249,707 | 488,164,097 | 4,882.50 | 4,881.64 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 109,748 | 24,474 | 109,748 | 24,474 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 321,661 | 236,387 | 321,661 | 236,387 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 321,703 | 236,429 | 321,703 | 236,429 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 119,293 | 34,019 | 119,293 | 34,019 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,889,167 | 2,803,393 | 28,891.67 | 28,033.93 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,082,284 | 996,510 | 33,821.38 | 31,140.94 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 195,692 | 110,449 | 6,115.38 | 3,451.53 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,837 | 14,563 | 99,837 | 14,563 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 177,708 | 92,465 | 5,553.38 | 2,889.53 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 99,107 | 13,833 | 99,107 | 13,833 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 551,059 | 465,430 | 17,220.59 | 14,544.69 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 119,298 | 34,024 | 119,298 | 34,024 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 321,711 | 236,437 | 321,711 | 236,437 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 320,972 | 235,698 | 3,209.72 | 2,356.98 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 321,855 | 236,581 | 3,218.55 | 2,365.81 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,917 | 14,643 | 99,917 | 14,643 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 99,116 | 13,842 | 99,116 | 13,842 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 103,205 | 17,431 | 103,205 | 17,431 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 723,760 | 638,017 | 22,617.50 | 19,938.03 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 197,818 | 112,044 | 197,818 | 112,044 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,677 | 112,903 | 198,677 | 112,903 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 321,780 | 236,506 | 3,217.80 | 2,365.06 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 181,986 | 96,733 | 5,687.06 | 3,022.91 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,276 | 10,386 | 95,276 | 10,386 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 247,519 | 160,244 | 247,519 | 160,244 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,025,954 | 1,939,740 | 20,259.54 | 19,397.40 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,798 | 105,024 | 190,798 | 105,024 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,269 | 16,495 | 102,269 | 16,495 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 193,793 | 108,019 | 193,793 | 108,019 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,646 | 12,872 | 98,646 | 12,872 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 550,989 | 465,360 | 17,218.41 | 14,542.50 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 320,790 | 235,516 | 3,207.90 | 2,355.16 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 523,640 | 438,366 | 523,640 | 438,366 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 29,738,911 | 29,653,637 | 29,738,911 | 29,653,637 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 29,748,853 | 29,663,579 | 29,748,853 | 29,663,579 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 19,539,369 | 19,454,095 | 19,539,369 | 19,454,095 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 479,024,656 | 478,166,927 | 47,902.47 | 47,816.69 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 4,514,303 | 4,428,529 | 141,071.97 | 138,391.53 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,625,013 | 2,539,884 | 82,031.66 | 79,371.38 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 340,625 | 255,351 | 340,625 | 255,351 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,883,321 | 1,798,192 | 58,853.78 | 56,193.50 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 260,105 | 174,831 | 260,105 | 174,831 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,706,208 | 3,620,076 | 115,819 | 113,127.38 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 19,539,374 | 19,454,100 | 19,539,374 | 19,454,100 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 29,748,861 | 29,663,587 | 29,748,861 | 29,663,587 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 29,738,102 | 29,652,828 | 2,973.81 | 2,965.28 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 29,818,185 | 29,732,911 | 2,981.82 | 2,973.29 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,705 | 255,431 | 340,705 | 255,431 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 260,114 | 174,840 | 260,114 | 174,840 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 346,210 | 260,436 | 346,210 | 260,436 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,596,425 | 4,510,439 | 143,638.28 | 140,951.22 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,323 | 515,549 | 601,323 | 515,549 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,612 | 515,838 | 601,612 | 515,838 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 95,387 | 10,497 | 95,387 | 10,497 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 29,887,410 | 29,802,136 | 2,988.74 | 2,980.21 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,644,909 | 1,559,635 | 51,403.41 | 48,738.59 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 95,396 | 10,506 | 95,396 | 10,506 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 733,021 | 645,746 | 733,021 | 645,746 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 286,658,635 | 284,935,719 | 28,665.86 | 28,493.57 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 691,189 | 605,415 | 691,189 | 605,415 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,999 | 180,225 | 265,999 | 180,225 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 694,978 | 609,204 | 694,978 | 609,204 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,650 | 173,876 | 259,650 | 173,876 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,704,828 | 3,618,728 | 115,775.88 | 113,085.25 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 29,787,420 | 29,702,146 | 2,978.74 | 2,970.21 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 439,958 | 354,684 | 439,958 | 354,684 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 331,225,752 | 331,140,478 | 331,225,752 | 331,140,478 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 331,325,694 | 331,240,420 | 331,325,694 | 331,240,420 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 109,740,647 | 109,655,373 | 109,740,647 | 109,655,373 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,004,253,964 | 10,995,848,123 | 110,042.54 | 109,958.48 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,798,534 | 6,712,760 | 212,454.19 | 209,773.75 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,640,603 | 6,555,474 | 207,518.84 | 204,858.56 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 421,124 | 335,850 | 421,124 | 335,850 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,136,156 | 4,051,027 | 129,254.88 | 126,594.59 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 340,520 | 255,246 | 340,520 | 255,246 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,286,304 | 7,200,172 | 227,697 | 225,005.38 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 109,740,652 | 109,655,378 | 109,740,652 | 109,655,378 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 331,325,702 | 331,240,428 | 331,325,702 | 331,240,428 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 331,224,943 | 331,139,669 | 3,312.25 | 3,311.40 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 332,025,026 | 331,939,752 | 3,320.25 | 3,319.40 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,204 | 335,930 | 421,204 | 335,930 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,529 | 255,255 | 340,529 | 255,255 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 428,376 | 342,602 | 428,376 | 342,602 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,538,573 | 7,452,587 | 235,580.41 | 232,893.34 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,477 | 597,703 | 683,477 | 597,703 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 832,426 | 746,194 | 832,426 | 746,194 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,387 | 10,497 | 95,387 | 10,497 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 332,724,251 | 332,638,977 | 3,327.24 | 3,326.39 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,693,278 | 2,608,004 | 84,164.94 | 81,500.12 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,396 | 10,506 | 95,396 | 10,506 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 567,384 | 480,109 | 567,384 | 480,109 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,265,748,482 | 6,248,863,895 | 62,657.48 | 62,488.64 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,634 | 590,860 | 676,634 | 590,860 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,664 | 261,890 | 347,664 | 261,890 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 680,925 | 595,151 | 680,925 | 595,151 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 340,068 | 254,294 | 340,068 | 254,294 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,287,419 | 7,201,319 | 227,731.84 | 225,041.22 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 331,724,261 | 331,638,987 | 3,317.24 | 3,316.39 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 193,658 | 108,048 | 193,658 | 108,048 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 458,028 | 372,418 | 458,028 | 372,418 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 458,070 | 372,460 | 458,070 | 372,460 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 205,637 | 120,027 | 205,637 | 120,027 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,319,412 | 3,233,302 | 33,194.12 | 32,333.02 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,330,647 | 1,244,537 | 41,582.72 | 38,891.78 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 327,440 | 241,861 | 10,232.50 | 7,558.16 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 183,625 | 98,015 | 183,625 | 98,015 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 289,790 | 204,211 | 9,055.94 | 6,381.59 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 182,759 | 97,149 | 182,759 | 97,149 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 745,918 | 659,953 | 23,309.94 | 20,623.53 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 205,642 | 120,032 | 205,642 | 120,032 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 458,078 | 372,468 | 458,078 | 372,468 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 457,339 | 371,729 | 4,573.39 | 3,717.29 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 458,222 | 372,612 | 4,582.22 | 3,726.12 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 183,705 | 98,095 | 183,705 | 98,095 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 182,768 | 97,158 | 182,768 | 97,158 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,915 | 100,805 | 186,915 | 100,805 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 890,469 | 804,390 | 27,827.16 | 25,137.19 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 360,311 | 274,201 | 360,311 | 274,201 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,221 | 275,111 | 361,221 | 275,111 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,251 | 11,025 | 96,251 | 11,025 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 458,147 | 372,537 | 4,581.47 | 3,725.37 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,294 | 195,565 | 8,790.44 | 6,111.41 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,260 | 11,034 | 96,260 | 11,034 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 400,990 | 313,493 | 400,990 | 313,493 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,065,064 | 1,978,626 | 20,650.64 | 19,786.26 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,929 | 267,819 | 353,929 | 267,819 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,843 | 99,733 | 185,843 | 99,733 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 358,468 | 272,358 | 358,468 | 272,358 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 182,220 | 96,110 | 182,220 | 96,110 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 745,808 | 659,843 | 23,306.50 | 20,620.09 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 457,157 | 371,547 | 4,571.57 | 3,715.47 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 448,927 | 363,431 | 448,927 | 363,431 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 37,041,269 | 36,955,773 | 37,041,269 | 36,955,773 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 37,051,211 | 36,965,715 | 37,051,211 | 36,965,715 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 24,086,703 | 24,001,207 | 24,086,703 | 24,001,207 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 528,217,377 | 527,357,448 | 52,821.74 | 52,735.74 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 5,114,551 | 5,028,555 | 159,829.72 | 157,142.34 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 788,671 | 703,196 | 24,645.97 | 21,974.88 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 185,164 | 99,668 | 185,164 | 99,668 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 665,849 | 580,374 | 20,807.78 | 18,136.69 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 184,508 | 99,012 | 184,508 | 99,012 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,208,271 | 3,121,793 | 100,258.47 | 97,556.03 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 24,086,708 | 24,001,212 | 24,086,708 | 24,001,212 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 37,051,219 | 36,965,723 | 37,051,219 | 36,965,723 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 37,040,694 | 36,955,084 | 3,704.07 | 3,695.51 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 37,120,777 | 37,035,167 | 3,712.08 | 3,703.52 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,244 | 99,748 | 185,244 | 99,748 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,517 | 99,021 | 184,517 | 99,021 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 190,671 | 104,675 | 190,671 | 104,675 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,313,458 | 4,227,094 | 134,795.56 | 132,096.69 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,342 | 518,346 | 604,342 | 518,346 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 604,856 | 518,860 | 604,856 | 518,860 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 96,371 | 11,145 | 96,371 | 11,145 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 37,190,002 | 37,104,392 | 3,719.00 | 3,710.44 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,832,992 | 1,747,527 | 57,281 | 54,610.22 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 400,990 | 313,493 | 400,990 | 313,493 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 297,143,223 | 295,413,206 | 29,714.32 | 29,541.32 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 696,228 | 610,232 | 696,228 | 610,232 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,324 | 104,328 | 190,324 | 104,328 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 702,537 | 616,541 | 702,537 | 616,541 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 183,975 | 97,979 | 183,975 | 97,979 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,199,883 | 3,113,550 | 99,996.34 | 97,298.44 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 37,090,012 | 37,004,402 | 3,709.00 | 3,700.44 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 284,093 | 198,597 | 284,093 | 198,597 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 414,619,461 | 414,533,965 | 414,619,461 | 414,533,965 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 414,719,403 | 414,633,907 | 414,719,403 | 414,633,907 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 130,710,816 | 130,625,320 | 130,710,816 | 130,625,320 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,631,005,454 | 11,622,577,877 | 116,310.05 | 116,225.78 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,278,916 | 7,192,920 | 227,466.12 | 224,778.75 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 899,877 | 814,402 | 28,121.16 | 25,450.06 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 186,151 | 100,655 | 186,151 | 100,655 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 691,860 | 606,385 | 21,620.62 | 18,949.53 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 185,411 | 99,915 | 185,411 | 99,915 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,841,429 | 3,754,951 | 120,044.66 | 117,342.22 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 130,710,821 | 130,625,325 | 130,710,821 | 130,625,325 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 414,719,411 | 414,633,915 | 414,719,411 | 414,633,915 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 414,618,886 | 414,533,276 | 4,146.19 | 4,145.33 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 415,418,969 | 415,333,359 | 4,154.19 | 4,153.33 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,231 | 100,735 | 186,231 | 100,735 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,420 | 99,924 | 185,420 | 99,924 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,325 | 107,329 | 193,325 | 107,329 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,710,853 | 6,624,489 | 209,714.16 | 207,015.28 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,209 | 681,213 | 767,209 | 681,213 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,068,860 | 982,395 | 1,068,860 | 982,395 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,371 | 11,145 | 96,371 | 11,145 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 416,118,194 | 416,032,584 | 4,161.18 | 4,160.33 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,641,787 | 2,556,322 | 82,555.84 | 79,885.06 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 400,990 | 313,493 | 400,990 | 313,493 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,398,350,844 | 6,381,396,360 | 63,983.51 | 63,813.96 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,680 | 594,684 | 680,680 | 594,684 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,477 | 106,481 | 192,477 | 106,481 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 847,979 | 761,983 | 847,979 | 761,983 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 184,881 | 98,885 | 184,881 | 98,885 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,837,558 | 3,751,225 | 119,923.69 | 117,225.78 |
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
| history-ring | retained | 100 | populate | 100 / entry | 1 | 588,058 | 502,658 | 5,880.58 | 5,026.58 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 325,022 | 239,494 | 10,156.94 | 7,484.19 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,957 | 93,429 | 178,957 | 93,429 |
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
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,471,090 | 43,763,212 | 4,547.11 | 4,376.32 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 489,290 | 403,762 | 15,290.31 | 12,617.56 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 348,481 | 262,953 | 348,481 | 262,953 |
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
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 484,801,533 | 468,064,663 | 4,848.02 | 4,680.65 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 650,112 | 564,584 | 20,316 | 17,643.25 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,957 | 253,429 | 338,957 | 253,429 |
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
| history-ring | stable | 100 | populate | 100 / entry | 1 | 723,134 | 637,512 | 7,231.34 | 6,375.12 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,288 | 389,538 | 14,852.75 | 12,173.06 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,626 | 253,876 | 339,626 | 253,876 |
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
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,573,065 | 43,860,747 | 4,557.31 | 4,386.07 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 638,924 | 553,174 | 19,966.38 | 17,286.69 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 508,045 | 422,295 | 508,045 | 422,295 |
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
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 493,857,540 | 477,077,158 | 4,938.58 | 4,770.77 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 719,570 | 633,820 | 22,486.56 | 19,806.88 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,626 | 413,876 | 499,626 | 413,876 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 177,404 | 92,178 | 177,404 | 92,178 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,484 | 179,258 | 8,265.12 | 5,601.81 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,956 | 94,844 | 22,494.50 | 11,855.50 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 114,864 | 29,590 | 114,864 | 29,590 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 189,382 | 104,108 | 1,893.82 | 1,041.08 |
| map | retained | 100 | any_first | 1 / entries | 1 | 114,893 | 29,619 | 114,893 | 29,619 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 190,303 | 105,029 | 1,903.03 | 1,050.29 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,341,571 | 2,255,797 | 23,415.71 | 22,557.97 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 656,695 | 570,921 | 20,521.72 | 17,841.28 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 140,760 | 55,486 | 5,630.40 | 2,219.44 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 100,593 | 15,319 | 100,593 | 15,319 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 103,644 | 18,370 | 103,644 | 18,370 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,912,860 | 4,825,187 | 49,128.60 | 48,251.87 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,858,761 | 4,772,987 | 48,587.61 | 47,729.87 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 124,924 | 39,650 | 4,996.96 | 1,586 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 134,643 | 49,369 | 5,385.72 | 1,974.76 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 212,211 | 126,437 | 212,211 | 126,437 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 115,181 | 29,407 | 115,181 | 29,407 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,103 | 1,278,329 | 42,628.22 | 39,947.78 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,388 | 1,286,614 | 42,887.12 | 40,206.69 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,678,353 | 1,592,579 | 52,448.53 | 49,768.09 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,576,958 | 2,489,285 | 25,769.58 | 24,892.85 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,523,816 | 2,438,042 | 25,238.16 | 24,380.42 |
| map | retained | 100 | find_first | 1 / entries | 1 | 114,883 | 29,609 | 114,883 | 29,609 |
| map | retained | 100 | find_last | 100 / entries | 1 | 190,039 | 104,765 | 1,900.39 | 1,047.65 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 149,952 | 64,678 | 2,940.24 | 1,268.20 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 190,186 | 104,912 | 1,901.86 | 1,049.12 |
| map | retained | 100 | first | 1 / calls | 1 | 115,383 | 30,109 | 115,383 | 30,109 |
| map | retained | 100 | fold | 100 / entries | 1 | 198,210 | 112,936 | 1,982.10 | 1,129.36 |
| map | retained | 100 | for_each | 100 / entries | 1 | 190,370 | 105,096 | 1,903.70 | 1,050.96 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,746,872 | 4,659,212 | 47,468.72 | 46,592.12 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 333,708 | 248,434 | 10,428.38 | 7,763.56 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 101,051 | 15,777 | 101,051 | 15,777 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 100,911 | 15,637 | 100,911 | 15,637 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 103,586 | 18,312 | 103,586 | 18,312 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 103,709 | 18,435 | 103,709 | 18,435 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 207,834 | 122,060 | 207,834 | 122,060 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,374 | 125,600 | 211,374 | 125,600 |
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
| map | retained | 100 | new | 1 / calls | 1 | 244,271 | 157,009 | 244,271 | 157,009 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,816 | 132,042 | 217,816 | 132,042 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,710 | 124,936 | 210,710 | 124,936 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,741,735 | 4,656,289 | 47,417.35 | 46,562.89 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 207,144 | 121,370 | 207,144 | 121,370 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,684 | 124,910 | 210,684 | 124,910 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 145,724 | 60,450 | 5,828.96 | 2,418 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 139,639 | 54,365 | 5,585.56 | 2,174.60 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 131,616 | 46,342 | 5,264.64 | 1,853.68 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 125,779 | 40,505 | 5,031.16 | 1,620.20 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 144,522 | 59,248 | 5,780.88 | 2,369.92 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 138,680 | 53,406 | 5,547.20 | 2,136.24 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 291,027 | 205,253 | 291,027 | 205,253 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 115,178 | 29,404 | 115,178 | 29,404 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 212,164 | 126,390 | 212,164 | 126,390 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 115,126 | 29,352 | 115,126 | 29,352 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,188,955 | 4,103,181 | 41,889.55 | 41,031.81 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 971,193 | 885,419 | 30,349.78 | 27,669.34 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 128,320 | 43,046 | 4,010 | 1,345.19 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 140,447 | 55,173 | 4,388.97 | 1,724.16 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 127,834 | 42,560 | 3,994.81 | 1,330 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 127,824 | 42,550 | 3,994.50 | 1,329.69 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 139,549 | 54,275 | 4,360.91 | 1,696.09 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 139,416 | 54,142 | 4,356.75 | 1,691.94 |
| map | retained | 100 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 208,264 | 122,490 | 208,264 | 122,490 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,405 | 125,631 | 211,405 | 125,631 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,632 | 205,858 | 291,632 | 205,858 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 115,148 | 29,374 | 115,148 | 29,374 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 291,416 | 205,642 | 291,416 | 205,642 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 115,161 | 29,387 | 115,161 | 29,387 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,678,137 | 1,592,363 | 52,441.78 | 49,761.34 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 290,276 | 205,002 | 2,902.76 | 2,050.02 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 166,526 | 81,252 | 5,203.94 | 2,539.12 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 124,445 | 39,171 | 4,977.80 | 1,566.84 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 134,317 | 49,043 | 5,372.68 | 1,961.72 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 212,215 | 126,441 | 212,215 | 126,441 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,946 | 144,172 | 229,946 | 144,172 |
| map | retained | 100 | values_full | 100 / entries | 1 | 191,194 | 105,920 | 1,911.94 | 1,059.20 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 134,288 | 49,014 | 4,196.50 | 1,531.69 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 134,170 | 48,896 | 5,366.80 | 1,955.84 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 194,205 | 108,931 | 194,205 | 108,931 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,719,497 | 9,634,223 | 971.95 | 963.42 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 194,234 | 108,960 | 194,234 | 108,960 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,809,518 | 9,724,244 | 980.95 | 972.42 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 412,837,019 | 411,979,279 | 41,283.70 | 41,197.93 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 2,944,401 | 2,858,627 | 92,012.53 | 89,332.09 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 633,000 | 547,726 | 19,781.25 | 17,116.44 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 345,227 | 259,953 | 345,227 | 259,953 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 342,774 | 257,500 | 342,774 | 257,500 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 499,374,096 | 499,286,429 | 49,937.41 | 49,928.64 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 517,783,880 | 516,926,140 | 51,778.39 | 51,692.61 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 453,659 | 368,385 | 14,176.84 | 11,512.03 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 626,736 | 541,462 | 19,585.50 | 16,920.69 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 693,432 | 607,658 | 693,432 | 607,658 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 359,075 | 273,301 | 359,075 | 273,301 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 3,434,819 | 3,349,045 | 107,338.09 | 104,657.66 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,151,341 | 2,065,567 | 67,229.41 | 64,548.97 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 2,312,978 | 2,227,204 | 72,280.56 | 69,600.12 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 252,402,243 | 252,314,576 | 25,240.22 | 25,231.46 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 266,047,198 | 265,189,458 | 26,604.72 | 26,518.95 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 194,224 | 108,950 | 194,224 | 108,950 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,799,354 | 9,714,080 | 979.94 | 971.41 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,437,864 | 5,352,590 | 1,087.36 | 1,070.30 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,799,501 | 9,714,227 | 979.95 | 971.42 |
| map | retained | 10,000 | first | 1 / calls | 1 | 194,724 | 109,450 | 194,724 | 109,450 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,619,316 | 10,534,042 | 1,061.93 | 1,053.40 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,888,776 | 9,803,502 | 988.88 | 980.35 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 499,615,159 | 499,527,455 | 49,961.52 | 49,952.75 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,341,779 | 1,256,650 | 41,930.59 | 39,270.31 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 425,676 | 340,402 | 425,676 | 340,402 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 425,542 | 340,268 | 425,542 | 340,268 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 342,713 | 257,439 | 342,713 | 257,439 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 342,830 | 257,556 | 342,830 | 257,556 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 691,284 | 605,510 | 691,284 | 605,510 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 698,123 | 612,349 | 698,123 | 612,349 |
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
| map | retained | 10,000 | new | 1 / calls | 1 | 244,326 | 157,020 | 244,326 | 157,020 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 295,131 | 209,357 | 295,131 | 209,357 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 533,323 | 447,549 | 533,323 | 447,549 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 527,328,028 | 525,588,291 | 52,732.80 | 52,558.83 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 690,594 | 604,820 | 690,594 | 604,820 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 697,433 | 611,659 | 697,433 | 611,659 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 663,428 | 578,154 | 20,732.12 | 18,067.31 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 632,335 | 547,061 | 19,760.47 | 17,095.66 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 485,604 | 400,330 | 15,175.12 | 12,510.31 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 454,780 | 369,506 | 14,211.88 | 11,547.06 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 662,224 | 576,950 | 20,694.50 | 18,029.69 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 631,367 | 546,093 | 19,730.22 | 17,065.41 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,913 | 444,139 | 529,913 | 444,139 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 359,372 | 273,598 | 359,372 | 273,598 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 693,385 | 607,611 | 693,385 | 607,611 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 359,020 | 273,246 | 359,020 | 273,246 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 498,794,023 | 497,936,283 | 49,879.40 | 49,793.63 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,936,784 | 1,851,010 | 60,524.50 | 57,844.06 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 398,026 | 312,752 | 12,438.31 | 9,773.50 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 571,679 | 486,405 | 17,864.97 | 15,200.16 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 397,540 | 312,266 | 12,423.12 | 9,758.31 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 397,530 | 312,256 | 12,422.81 | 9,758 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 571,043 | 485,769 | 17,845.09 | 15,180.28 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 570,648 | 485,374 | 17,832.75 | 15,167.94 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 691,715 | 605,941 | 691,715 | 605,941 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 698,155 | 612,381 | 698,155 | 612,381 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 610,520 | 524,746 | 610,520 | 524,746 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 359,352 | 273,578 | 359,352 | 273,578 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 610,303 | 524,529 | 610,303 | 524,529 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 359,356 | 273,582 | 359,356 | 273,582 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,319,594 | 2,233,820 | 72,487.31 | 69,806.88 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,789,682 | 19,704,408 | 1,978.97 | 1,970.44 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 335,637 | 250,363 | 10,488.66 | 7,823.84 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 453,151 | 367,877 | 14,160.97 | 11,496.16 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 626,183 | 540,909 | 19,568.22 | 16,903.41 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 693,436 | 607,662 | 693,436 | 607,662 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 720,589 | 634,815 | 720,589 | 634,815 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,958,900 | 9,873,626 | 995.89 | 987.36 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 303,399 | 218,125 | 9,481.22 | 6,816.41 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 626,246 | 540,972 | 19,570.19 | 16,905.38 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 193,035 | 107,761 | 193,035 | 107,761 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,311,805 | 95,226,531 | 953.12 | 952.27 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 193,064 | 107,790 | 193,064 | 107,790 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,211,826 | 96,126,552 | 962.12 | 961.27 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 5,551,155,149 | 5,542,749,297 | 55,511.55 | 55,427.49 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 3,210,113 | 3,124,339 | 100,316.03 | 97,635.59 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 798,456 | 713,182 | 24,951.75 | 22,286.94 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 351,270 | 265,996 | 351,270 | 265,996 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 344,354 | 259,080 | 344,354 | 259,080 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,040,747,797 | 5,040,660,130 | 50,407.48 | 50,406.60 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,609,584,091 | 5,601,178,239 | 56,095.84 | 56,011.78 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 538,233 | 452,959 | 16,819.78 | 14,154.97 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 791,434 | 706,160 | 24,732.31 | 22,067.50 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,512 | 622,738 | 708,512 | 622,738 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 356,078 | 270,304 | 356,078 | 270,304 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,319 | 8,977,545 | 283,228.72 | 280,548.28 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,648 | 2,214,874 | 71,895.25 | 69,214.81 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,950,409 | 2,864,635 | 92,200.28 | 89,519.84 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,560,767,360 | 2,560,679,693 | 25,607.67 | 25,606.80 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,089,821,048 | 3,081,415,196 | 30,898.21 | 30,814.15 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 193,054 | 107,780 | 193,054 | 107,780 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,111,662 | 96,026,388 | 961.12 | 960.26 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,515,307 | 52,430,033 | 1,050.29 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,111,809 | 96,026,535 | 961.12 | 960.27 |
| map | retained | 100,000 | first | 1 / calls | 1 | 193,554 | 108,280 | 193,554 | 108,280 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,311,624 | 104,226,350 | 1,043.12 | 1,042.26 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,011,084 | 96,925,810 | 970.11 | 969.26 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,041,717,096 | 5,041,629,392 | 50,417.17 | 50,416.29 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,538,999 | 4,453,870 | 141,843.72 | 139,183.44 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 431,719 | 346,445 | 431,719 | 346,445 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 431,585 | 346,311 | 431,585 | 346,311 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 344,293 | 259,019 | 344,293 | 259,019 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 344,410 | 259,136 | 344,410 | 259,136 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 707,132 | 621,358 | 707,132 | 621,358 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 692,686 | 606,912 | 692,686 | 606,912 |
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
| map | retained | 100,000 | new | 1 / calls | 1 | 244,326 | 157,020 | 244,326 | 157,020 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 291,219 | 205,445 | 291,219 | 205,445 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,947 | 451,173 | 536,947 | 451,173 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,908,786,401 | 6,891,729,293 | 69,087.86 | 68,917.29 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 706,442 | 620,668 | 706,442 | 620,668 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,996 | 606,222 | 691,996 | 606,222 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 836,858 | 751,584 | 26,151.81 | 23,487 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 796,909 | 711,635 | 24,903.41 | 22,238.59 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 579,984 | 494,710 | 18,124.50 | 15,459.69 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 539,284 | 454,010 | 16,852.62 | 14,187.81 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 836,585 | 751,311 | 26,143.28 | 23,478.47 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 795,851 | 710,577 | 24,870.34 | 22,205.53 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 545,377 | 459,603 | 545,377 | 459,603 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 356,375 | 270,601 | 356,375 | 270,601 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 708,465 | 622,691 | 708,465 | 622,691 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 356,023 | 270,249 | 356,023 | 270,249 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,897,760,369 | 5,889,354,517 | 58,977.60 | 58,893.55 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,034,371 | 1,948,597 | 63,574.09 | 60,893.66 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 492,164 | 406,890 | 15,380.12 | 12,715.31 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 665,119 | 579,845 | 20,784.97 | 18,120.16 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,678 | 406,404 | 15,364.94 | 12,700.12 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,668 | 406,394 | 15,364.62 | 12,699.81 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,507 | 578,233 | 20,734.59 | 18,069.78 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 664,088 | 578,814 | 20,752.75 | 18,087.94 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 707,563 | 621,789 | 707,563 | 621,789 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 692,718 | 606,944 | 692,718 | 606,944 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 626,043 | 540,269 | 626,043 | 540,269 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,842 | 271,068 | 356,842 | 271,068 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,767 | 539,993 | 625,767 | 539,993 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 356,359 | 270,585 | 356,359 | 270,585 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,957,044 | 2,871,270 | 92,407.62 | 89,727.19 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,011,990 | 195,926,716 | 1,960.12 | 1,959.27 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 405,466 | 320,192 | 12,670.81 | 10,006 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 537,725 | 452,451 | 16,803.91 | 14,139.09 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 791,111 | 705,837 | 24,722.22 | 22,057.41 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 708,516 | 622,742 | 708,516 | 622,742 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 712,155 | 626,381 | 712,155 | 626,381 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,711,208 | 97,625,934 | 977.11 | 976.26 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 373,228 | 287,954 | 11,663.38 | 8,998.56 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 790,944 | 705,670 | 24,717 | 22,052.19 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 204,487 | 118,874 | 204,487 | 118,874 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 281,789 | 196,176 | 2,817.89 | 1,961.76 |
| map | stable | 100 | any_first | 1 / entries | 1 | 204,516 | 118,903 | 204,516 | 118,903 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 282,710 | 197,097 | 2,827.10 | 1,970.97 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,604,955 | 2,518,842 | 26,049.55 | 25,188.42 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 860,310 | 774,197 | 26,884.69 | 24,193.66 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 231,079 | 145,466 | 9,243.16 | 5,818.64 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 190,304 | 104,691 | 190,304 | 104,691 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 193,355 | 107,742 | 193,355 | 107,742 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,374,385 | 5,286,373 | 53,743.85 | 52,863.73 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,325,422 | 5,239,309 | 53,254.22 | 52,393.09 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 215,419 | 129,806 | 8,616.76 | 5,192.24 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 224,962 | 139,349 | 8,998.48 | 5,573.96 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,762 | 295,649 | 381,762 | 295,649 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,814 | 118,701 | 204,814 | 118,701 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,520 | 1,660,407 | 54,578.75 | 51,887.72 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,754,805 | 1,668,692 | 54,837.66 | 52,146.62 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,057,627 | 1,971,514 | 64,300.84 | 61,609.81 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,697,482 | 2,609,470 | 26,974.82 | 26,094.70 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,647,566 | 2,561,453 | 26,475.66 | 25,614.53 |
| map | stable | 100 | find_first | 1 / entries | 1 | 204,506 | 118,893 | 204,506 | 118,893 |
| map | stable | 100 | find_last | 100 / entries | 1 | 282,446 | 196,833 | 2,824.46 | 1,968.33 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 240,967 | 155,354 | 4,724.84 | 3,046.16 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 282,593 | 196,980 | 2,825.93 | 1,969.80 |
| map | stable | 100 | first | 1 / calls | 1 | 205,006 | 119,393 | 205,006 | 119,393 |
| map | stable | 100 | fold | 100 / entries | 1 | 290,617 | 205,004 | 2,906.17 | 2,050.04 |
| map | stable | 100 | for_each | 100 / entries | 1 | 282,777 | 197,164 | 2,827.77 | 1,971.64 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,181,858 | 5,093,859 | 51,818.58 | 50,938.59 |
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
| map | stable | 100 | new | 1 / calls | 1 | 401,693 | 314,095 | 401,693 | 314,095 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,460 | 301,347 | 387,460 | 301,347 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,350 | 294,237 | 380,350 | 294,237 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,246,474 | 5,160,570 | 52,464.74 | 51,605.70 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 376,591 | 290,478 | 376,591 | 290,478 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 380,131 | 294,018 | 380,131 | 294,018 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 239,641 | 154,028 | 9,585.64 | 6,161.12 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 233,556 | 147,943 | 9,342.24 | 5,917.72 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 222,111 | 136,498 | 8,884.44 | 5,459.92 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 216,274 | 130,661 | 8,650.96 | 5,226.44 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 238,439 | 152,826 | 9,537.56 | 6,113.04 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 232,597 | 146,984 | 9,303.88 | 5,879.36 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 467,683 | 381,570 | 467,683 | 381,570 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 204,811 | 118,698 | 204,811 | 118,698 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,715 | 295,602 | 381,715 | 295,602 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 204,759 | 118,646 | 204,759 | 118,646 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,885,496 | 4,799,383 | 48,854.96 | 47,993.83 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,256,621 | 1,170,508 | 39,269.41 | 36,578.38 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 218,815 | 133,202 | 6,837.97 | 4,162.56 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 230,766 | 145,153 | 7,211.44 | 4,536.03 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 218,329 | 132,716 | 6,822.78 | 4,147.38 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 218,319 | 132,706 | 6,822.47 | 4,147.06 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 229,868 | 144,255 | 7,183.38 | 4,507.97 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 229,735 | 144,122 | 7,179.22 | 4,503.81 |
| map | stable | 100 | storage | 1 / calls | 1 | 95,492 | 10,266 | 95,492 | 10,266 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 377,815 | 291,702 | 377,815 | 291,702 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 380,852 | 294,739 | 380,852 | 294,739 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 469,306 | 383,193 | 469,306 | 383,193 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 205,015 | 118,902 | 205,015 | 118,902 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 468,856 | 382,743 | 468,856 | 382,743 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 204,794 | 118,681 | 204,794 | 118,681 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,057,411 | 1,971,298 | 64,294.09 | 61,603.06 |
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
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 465,104,946 | 464,243,816 | 46,510.49 | 46,424.38 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 3,413,789 | 3,327,676 | 106,680.91 | 103,989.88 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 247,499 | 161,886 | 7,734.34 | 5,058.94 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 198,426 | 112,813 | 198,426 | 112,813 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 195,973 | 110,360 | 195,973 | 110,360 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 594,980,364 | 594,892,336 | 59,498.04 | 59,489.23 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 613,470,893 | 612,609,763 | 61,347.09 | 61,260.98 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 228,422 | 142,809 | 7,138.19 | 4,462.78 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 241,235 | 155,622 | 7,538.59 | 4,863.19 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 626,471 | 540,358 | 626,471 | 540,358 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 212,196 | 126,083 | 212,196 | 126,083 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 3,928,852 | 3,842,739 | 122,776.62 | 120,085.59 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,565,374 | 2,479,261 | 80,167.94 | 77,476.91 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 2,804,234 | 2,718,121 | 87,632.31 | 84,941.28 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 296,709,671 | 296,621,643 | 29,670.97 | 29,662.16 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 309,298,735 | 308,437,605 | 30,929.87 | 30,843.76 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 207,331 | 121,718 | 207,331 | 121,718 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,209,837 | 10,124,224 | 1,020.98 | 1,012.42 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,688,267 | 5,602,654 | 1,137.43 | 1,120.31 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,209,984 | 10,124,371 | 1,021.00 | 1,012.44 |
| map | stable | 10,000 | first | 1 / calls | 1 | 207,831 | 122,218 | 207,831 | 122,218 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,029,799 | 10,944,186 | 1,102.98 | 1,094.42 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,299,259 | 10,213,646 | 1,029.93 | 1,021.36 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 594,844,393 | 594,756,339 | 59,484.44 | 59,475.63 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,627,016 | 1,541,526 | 50,844.25 | 48,172.69 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 198,975 | 113,362 | 198,975 | 113,362 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 198,845 | 113,232 | 198,845 | 113,232 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 195,912 | 110,299 | 195,912 | 110,299 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 196,025 | 110,412 | 196,025 | 110,412 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 623,994 | 537,881 | 623,994 | 537,881 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 630,833 | 544,720 | 630,833 | 544,720 |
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
| map | stable | 10,000 | new | 1 / calls | 1 | 401,973 | 314,331 | 401,973 | 314,331 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,263 | 302,150 | 388,263 | 302,150 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 466,455 | 380,342 | 466,455 | 380,342 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 601,905,451 | 600,158,709 | 60,190.55 | 60,015.87 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 623,304 | 537,191 | 623,304 | 537,191 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 630,143 | 544,030 | 630,143 | 544,030 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 443,167 | 357,446 | 13,848.97 | 11,170.19 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 412,066 | 326,453 | 12,877.06 | 10,201.66 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 260,371 | 174,650 | 8,136.59 | 5,457.81 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 229,547 | 143,934 | 7,173.34 | 4,497.94 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 441,963 | 356,242 | 13,811.34 | 11,132.56 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 411,106 | 325,493 | 12,847.06 | 10,171.66 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 462,941 | 376,828 | 462,941 | 376,828 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 212,493 | 126,380 | 212,493 | 126,380 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 626,424 | 540,311 | 626,424 | 540,311 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 212,141 | 126,028 | 212,141 | 126,028 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 576,197,429 | 575,336,299 | 57,619.74 | 57,533.63 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,355,750 | 2,269,637 | 73,617.19 | 70,926.16 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 252,009 | 166,396 | 7,875.28 | 5,199.88 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 265,486 | 179,873 | 8,296.44 | 5,621.03 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 251,523 | 165,910 | 7,860.09 | 5,184.69 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 251,513 | 165,900 | 7,859.78 | 5,184.38 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 264,846 | 179,233 | 8,276.44 | 5,601.03 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 264,455 | 178,842 | 8,264.22 | 5,588.81 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 95,488 | 10,275 | 95,488 | 10,275 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 624,529 | 538,416 | 624,529 | 538,416 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 630,865 | 544,752 | 630,865 | 544,752 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 463,652 | 377,539 | 463,652 | 377,539 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 212,473 | 126,360 | 212,473 | 126,360 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 463,435 | 377,322 | 463,435 | 377,322 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 212,477 | 126,364 | 212,477 | 126,364 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,810,625 | 2,724,512 | 87,832.03 | 85,141 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,200,165 | 20,114,552 | 2,020.02 | 2,011.46 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 269,440 | 183,827 | 8,420 | 5,744.59 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 227,914 | 142,301 | 7,122.31 | 4,446.91 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 240,682 | 155,069 | 7,521.31 | 4,845.91 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 626,475 | 540,362 | 626,475 | 540,362 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 824,068 | 737,955 | 824,068 | 737,955 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,369,383 | 10,283,770 | 1,036.94 | 1,028.38 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 237,202 | 151,589 | 7,412.56 | 4,737.16 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 240,745 | 155,132 | 7,523.28 | 4,847.88 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 206,142 | 120,529 | 206,142 | 120,529 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,521,600 | 98,435,987 | 985.22 | 984.36 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 206,171 | 120,558 | 206,171 | 120,558 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,421,621 | 99,336,008 | 994.22 | 993.36 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 6,132,845,335 | 6,124,406,261 | 61,328.45 | 61,244.06 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 3,630,459 | 3,544,346 | 113,451.84 | 110,760.81 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 252,955 | 167,342 | 7,904.84 | 5,229.44 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 204,469 | 118,856 | 204,469 | 118,856 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 197,553 | 111,940 | 197,553 | 111,940 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,062,181,344 | 6,062,093,316 | 60,621.81 | 60,620.93 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,207,085,623 | 6,198,646,549 | 62,070.86 | 61,986.47 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 232,996 | 147,383 | 7,281.12 | 4,605.72 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 245,933 | 160,320 | 7,685.41 | 5,010 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,551 | 555,438 | 641,551 | 555,438 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,199 | 123,086 | 209,199 | 123,086 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,352 | 8,671,239 | 273,667.25 | 270,976.22 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,714,681 | 2,628,568 | 84,833.78 | 82,142.75 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,443,916 | 3,357,803 | 107,622.38 | 104,931.34 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,069,424,849 | 3,069,336,821 | 30,694.25 | 30,693.37 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,162,651,380 | 3,154,212,306 | 31,626.51 | 31,542.12 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 206,161 | 120,548 | 206,161 | 120,548 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,321,457 | 99,235,844 | 993.21 | 992.36 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,168,150 | 54,082,537 | 1,083.34 | 1,081.63 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,321,604 | 99,235,991 | 993.22 | 992.36 |
| map | stable | 100,000 | first | 1 / calls | 1 | 206,661 | 121,048 | 206,661 | 121,048 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,521,419 | 107,435,806 | 1,075.21 | 1,074.36 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,220,879 | 100,135,266 | 1,002.21 | 1,001.35 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,059,332,222 | 6,059,244,168 | 60,593.32 | 60,592.44 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,624,236 | 1,538,746 | 50,757.38 | 48,085.81 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 205,018 | 119,405 | 205,018 | 119,405 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 204,888 | 119,275 | 204,888 | 119,275 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 197,492 | 111,879 | 197,492 | 111,879 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 197,605 | 111,992 | 197,605 | 111,992 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 639,842 | 553,729 | 639,842 | 553,729 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 625,396 | 539,283 | 625,396 | 539,283 |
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
| map | stable | 100,000 | new | 1 / calls | 1 | 401,973 | 314,331 | 401,973 | 314,331 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,351 | 298,238 | 384,351 | 298,238 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,079 | 383,966 | 470,079 | 383,966 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,727,793,970 | 7,710,667,025 | 77,277.94 | 77,106.67 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 639,152 | 553,039 | 639,152 | 553,039 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 624,706 | 538,593 | 624,706 | 538,593 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 535,060 | 449,447 | 16,720.62 | 14,045.22 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 496,640 | 411,027 | 15,520 | 12,844.59 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 272,934 | 187,321 | 8,529.19 | 5,853.78 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 234,051 | 148,438 | 7,314.09 | 4,638.69 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 533,648 | 448,035 | 16,676.50 | 14,001.09 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 495,590 | 409,977 | 15,487.19 | 12,811.78 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 478,405 | 392,292 | 478,405 | 392,292 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 209,496 | 123,383 | 209,496 | 123,383 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 641,504 | 555,391 | 641,504 | 555,391 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 209,144 | 123,031 | 209,144 | 123,031 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,673,124,596 | 6,664,685,522 | 66,731.25 | 66,646.86 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,393,517 | 2,307,404 | 74,797.41 | 72,106.38 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 267,747 | 182,134 | 8,367.09 | 5,691.69 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 280,526 | 194,913 | 8,766.44 | 6,091.03 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 267,261 | 181,648 | 8,351.91 | 5,676.50 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 267,251 | 181,638 | 8,351.59 | 5,676.19 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 278,906 | 193,293 | 8,715.81 | 6,040.41 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 279,495 | 193,882 | 8,734.22 | 6,058.81 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 95,488 | 10,275 | 95,488 | 10,275 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 640,377 | 554,264 | 640,377 | 554,264 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 625,428 | 539,315 | 625,428 | 539,315 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 479,175 | 393,062 | 479,175 | 393,062 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 209,963 | 123,850 | 209,963 | 123,850 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 478,899 | 392,786 | 478,899 | 392,786 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 209,480 | 123,367 | 209,480 | 123,367 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,450,326 | 3,364,213 | 107,822.69 | 105,131.66 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,221,785 | 199,136,172 | 1,992.22 | 1,991.36 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 259,269 | 173,656 | 8,102.16 | 5,426.75 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 232,488 | 146,875 | 7,265.25 | 4,589.84 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 245,610 | 159,997 | 7,675.31 | 4,999.91 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 641,555 | 555,442 | 641,555 | 555,442 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 815,634 | 729,521 | 815,634 | 729,521 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,921,003 | 100,835,390 | 1,009.21 | 1,008.35 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 227,031 | 141,418 | 7,094.72 | 4,419.31 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 245,443 | 159,830 | 7,670.09 | 4,994.69 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 316,000 | 230,770 | 9,875 | 7,211.56 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 106,659 | 21,385 | 106,659 | 21,385 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 100,888 | 15,759 | 100,888 | 15,759 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,439,715 | 1,353,902 | 44,991.09 | 42,309.44 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 212,153 | 126,441 | 212,153 | 126,441 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 331,285 | 246,055 | 10,352.66 | 7,689.22 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 106,764 | 21,490 | 106,764 | 21,490 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 101,395 | 16,266 | 101,395 | 16,266 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 240,240 | 155,111 | 2,402.40 | 1,551.11 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 238,843 | 153,714 | 2,388.43 | 1,537.14 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,792,591 | 1,706,282 | 56,018.47 | 53,321.31 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 222,387 | 136,312 | 222,387 | 136,312 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,359 | 10,469 | 95,359 | 10,469 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,495 | 27,366 | 112,495 | 27,366 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,825 | 59,696 | 4,525.78 | 1,865.50 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,725 | 103,596 | 1,887.25 | 1,035.96 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 240,301 | 155,172 | 2,403.01 | 1,551.72 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,372 | 102,243 | 1,873.72 | 1,022.43 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,817 | 153,688 | 2,388.17 | 1,536.88 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,368 | 10,478 | 95,368 | 10,478 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,043,633 | 4,957,772 | 50,436.33 | 49,577.72 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,555,238 | 2,469,425 | 79,851.19 | 77,169.53 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,494 | 40,637 | 126,494 | 40,637 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 334,459 | 248,747 | 334,459 | 248,747 |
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
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 4,241,076 | 4,154,996 | 132,533.62 | 129,843.62 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 618,485 | 532,405 | 618,485 | 532,405 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,718,571 | 1,633,070 | 53,705.34 | 51,033.44 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 350,505 | 265,008 | 350,505 | 265,008 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 345,331 | 259,847 | 345,331 | 259,847 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,198,827 | 15,113,343 | 1,519.88 | 1,511.33 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,098,545 | 15,013,061 | 1,509.85 | 1,501.31 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 2,523,267 | 2,437,186 | 78,852.09 | 76,162.06 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 864,482 | 778,029 | 864,482 | 778,029 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 95,851 | 10,720 | 95,851 | 10,720 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 360,102 | 274,618 | 360,102 | 274,618 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 381,829 | 296,345 | 11,932.16 | 9,260.78 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,951,429 | 9,865,945 | 995.14 | 986.59 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,198,888 | 15,113,404 | 1,519.89 | 1,511.34 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,851,185 | 9,765,701 | 985.12 | 976.57 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,098,519 | 15,013,035 | 1,509.85 | 1,501.30 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 95,860 | 10,729 | 95,860 | 10,729 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 539,641,496 | 537,923,631 | 53,964.15 | 53,792.36 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,525,607 | 8,439,527 | 266,425.22 | 263,735.22 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 368,774 | 282,694 | 368,774 | 282,694 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,103,619 | 1,017,539 | 1,103,619 | 1,017,539 |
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
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,326,109 | 12,240,025 | 385,190.91 | 382,500.78 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 695,805 | 609,735 | 695,805 | 609,735 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,524,308 | 6,438,810 | 203,884.62 | 201,212.81 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 267,898 | 182,382 | 267,898 | 182,382 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 422,620 | 337,133 | 422,620 | 337,133 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,767,731 | 149,682,244 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,767,572 | 148,682,085 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,536,344 | 2,450,263 | 79,260.75 | 76,570.72 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 854,920 | 768,487 | 854,920 | 768,487 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,835 | 10,701 | 95,835 | 10,701 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 280,119 | 194,632 | 280,119 | 194,632 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,783 | 376,296 | 14,430.72 | 11,759.25 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,287,208 | 97,201,721 | 972.87 | 972.02 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,767,792 | 149,682,305 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,287,527 | 96,202,040 | 962.88 | 962.02 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,767,546 | 148,682,059 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,844 | 10,710 | 95,844 | 10,710 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,524,614,719 | 5,507,790,147 | 55,246.15 | 55,077.90 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,944,928 | 24,858,844 | 779,529 | 776,838.88 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,943 | 202,844 | 288,943 | 202,844 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,751,422 | 1,665,352 | 1,751,422 | 1,665,352 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 279,278 | 193,791 | 279,278 | 193,791 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 498,022 | 412,628 | 498,022 | 412,628 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 574,092 | 488,747 | 574,092 | 488,747 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,608,859 | 134,523,372 | 1,346.09 | 1,345.23 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,333,328 | 175,247,841 | 1,753.33 | 1,752.48 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 324,549 | 239,204 | 324,549 | 239,204 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 91,771 | 6,637 | 91,771 | 6,637 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 624,736 | 539,133 | 19,523 | 16,847.91 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 196,142 | 110,529 | 196,142 | 110,529 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 190,642 | 105,039 | 190,642 | 105,039 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,057,983 | 1,971,797 | 64,311.97 | 61,618.66 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 389,509 | 303,323 | 389,509 | 303,323 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 664,429 | 578,826 | 20,763.41 | 18,088.31 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 196,247 | 110,634 | 196,247 | 110,634 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 191,244 | 105,641 | 191,244 | 105,641 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 334,391 | 248,788 | 3,343.91 | 2,487.88 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 332,998 | 247,395 | 3,329.98 | 2,473.95 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,165,667 | 2,079,111 | 67,677.09 | 64,972.22 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,408 | 305,103 | 391,408 | 305,103 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,102 | 10,990 | 96,102 | 10,990 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 202,231 | 116,628 | 202,231 | 116,628 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 235,353 | 149,750 | 7,354.78 | 4,679.69 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,684 | 197,081 | 2,826.84 | 1,970.81 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,452 | 248,849 | 3,344.52 | 2,488.49 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 281,329 | 195,726 | 2,813.29 | 1,957.26 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 332,972 | 247,369 | 3,329.72 | 2,473.69 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,111 | 10,999 | 96,111 | 10,999 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,435,926 | 5,349,738 | 54,359.26 | 53,497.38 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,020,105 | 2,933,919 | 94,378.28 | 91,684.97 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 216,443 | 130,247 | 216,443 | 130,247 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 510,478 | 424,292 | 510,478 | 424,292 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 201,264 | 115,661 | 201,264 | 115,661 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 355,590 | 269,846 | 355,590 | 269,846 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 348,916 | 263,172 | 348,916 | 263,172 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 326,533 | 240,930 | 3,265.33 | 2,409.30 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 390,188 | 304,585 | 3,901.88 | 3,045.85 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 336,034 | 250,290 | 336,034 | 250,290 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 92,038 | 6,926 | 92,038 | 6,926 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,404,342 | 1,318,502 | 43,885.69 | 41,203.19 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 203,803 | 117,929 | 203,803 | 117,929 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 198,300 | 112,434 | 198,300 | 112,434 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 5,090,684 | 5,004,251 | 159,083.88 | 156,382.84 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 723,401 | 636,946 | 723,401 | 636,946 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,444,035 | 1,358,195 | 45,126.09 | 42,443.59 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 203,908 | 118,034 | 203,908 | 118,034 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 198,902 | 113,036 | 198,902 | 113,036 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,779,302 | 15,693,554 | 1,577.93 | 1,569.36 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,678,909 | 15,593,161 | 1,567.89 | 1,559.32 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 2,950,134 | 2,863,697 | 92,191.69 | 89,490.53 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 954,651 | 867,963 | 954,651 | 867,963 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 96,701 | 11,326 | 96,701 | 11,326 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 213,335 | 127,469 | 213,335 | 127,469 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 396,592 | 310,726 | 12,393.50 | 9,710.19 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,477,249 | 10,391,501 | 1,047.72 | 1,039.15 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,779,363 | 15,693,615 | 1,577.94 | 1,569.36 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,376,894 | 10,291,146 | 1,037.69 | 1,029.11 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,678,883 | 15,593,135 | 1,567.89 | 1,559.31 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 96,710 | 11,335 | 96,710 | 11,335 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 638,972,651 | 637,250,509 | 63,897.27 | 63,725.05 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,485,595 | 9,399,187 | 296,424.84 | 293,724.59 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 222,655 | 136,198 | 222,655 | 136,198 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,219,275 | 1,132,820 | 1,219,275 | 1,132,820 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 212,619 | 126,753 | 212,619 | 126,753 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 504,913 | 419,298 | 504,913 | 419,298 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 514,022 | 428,279 | 514,022 | 428,279 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 16,119,603 | 16,033,855 | 1,611.96 | 1,603.39 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 23,096,808 | 23,011,060 | 2,309.68 | 2,301.11 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 338,483 | 252,868 | 338,483 | 252,868 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 92,530 | 7,155 | 92,530 | 7,155 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 849,035 | 763,325 | 26,532.34 | 23,853.91 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 201,048 | 115,174 | 201,048 | 115,174 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 195,350 | 109,497 | 195,350 | 109,497 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,100,301 | 13,013,855 | 409,384.41 | 406,682.97 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 800,867 | 714,545 | 800,867 | 714,545 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 888,728 | 803,018 | 27,772.75 | 25,094.31 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 201,387 | 115,513 | 201,387 | 115,513 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 196,293 | 110,440 | 196,293 | 110,440 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,759,630 | 154,673,777 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,759,105 | 153,673,252 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,036,169 | 2,949,518 | 94,880.28 | 92,172.44 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 952,807 | 866,014 | 952,807 | 866,014 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,705 | 11,339 | 96,705 | 11,339 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 213,355 | 127,616 | 213,355 | 127,616 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 395,773 | 310,034 | 12,367.91 | 9,688.56 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,420 | 101,643,567 | 1,017.29 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,691 | 154,673,838 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,728,708 | 100,642,855 | 1,007.29 | 1,006.43 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,079 | 153,673,226 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,714 | 11,348 | 96,714 | 11,348 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,562,091,742 | 6,545,212,552 | 65,620.92 | 65,452.13 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,611,363 | 23,525,051 | 737,855.09 | 735,157.84 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 223,101 | 136,661 | 223,101 | 136,661 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,867,860 | 1,781,424 | 1,867,860 | 1,781,424 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 212,515 | 126,662 | 212,515 | 126,662 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 520,185 | 434,570 | 520,185 | 434,570 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 508,653 | 423,057 | 508,653 | 423,057 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,927,349 | 158,841,496 | 1,589.27 | 1,588.41 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,025,752 | 226,939,899 | 2,270.26 | 2,269.40 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 342,748 | 257,152 | 342,748 | 257,152 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,755 | 7,288 | 92,755 | 7,288 |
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
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 481,945 | 397,055 | 4,819.45 | 3,970.55 |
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
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 482,311 | 397,421 | 4,823.11 | 3,974.21 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 480,669 | 395,779 | 4,806.69 | 3,957.79 |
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
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 33,733,568 | 33,648,678 | 3,373.36 | 3,364.87 |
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
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 31,487,534 | 31,402,644 | 3,148.75 | 3,140.26 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 33,653,092 | 33,568,202 | 3,365.31 | 3,356.82 |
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
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 335,488,030 | 335,403,140 | 3,354.88 | 3,354.03 |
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
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 335,488,190 | 335,403,300 | 3,354.88 | 3,354.03 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 334,687,554 | 334,602,664 | 3,346.88 | 3,346.03 |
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
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 534,459 | 449,219 | 5,344.59 | 4,492.19 |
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
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 534,825 | 449,585 | 5,348.25 | 4,495.85 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 533,183 | 447,943 | 5,331.83 | 4,479.43 |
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
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 38,604,822 | 38,519,582 | 3,860.48 | 3,851.96 |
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
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 36,358,788 | 36,273,548 | 3,635.88 | 3,627.35 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 38,524,346 | 38,439,106 | 3,852.43 | 3,843.91 |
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
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 383,358,832 | 383,273,592 | 3,833.59 | 3,832.74 |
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
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 383,358,992 | 383,273,752 | 3,833.59 | 3,832.74 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 382,558,356 | 382,473,116 | 3,825.58 | 3,824.73 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,555,158 | 1,469,293 | 48,598.69 | 45,915.41 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 312,086 | 226,190 | 312,086 | 226,190 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 199,342 | 113,446 | 199,342 | 113,446 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,311 | 10,421 | 95,311 | 10,421 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,020,943 | 2,935,307 | 30,209.43 | 29,353.07 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,099,229 | 1,013,364 | 34,350.91 | 31,667.62 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 197,226 | 111,330 | 197,226 | 111,330 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 197,226 | 111,330 | 197,226 | 111,330 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,855 | 13,959 | 99,855 | 13,959 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,609 | 13,713 | 99,609 | 13,713 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 197,461 | 111,565 | 197,461 | 111,565 |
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
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,229,802 | 3,144,051 | 100,931.31 | 98,251.59 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,024,415 | 938,519 | 1,024,415 | 938,519 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,021,507 | 935,611 | 1,021,507 | 935,611 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 95,431 | 10,541 | 95,431 | 10,541 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 95,437 | 10,547 | 95,437 | 10,547 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 550,727,403 | 549,012,165 | 55,072.74 | 54,901.22 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 5,126,007 | 5,040,256 | 160,187.72 | 157,508 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 933,601 | 847,705 | 933,601 | 847,705 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 933,601 | 847,705 | 933,601 | 847,705 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,864 | 93,968 | 179,864 | 93,968 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,618 | 93,722 | 179,618 | 93,722 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 933,481 | 847,585 | 933,481 | 847,585 |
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
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,682,686 | 3,596,935 | 115,083.94 | 112,404.22 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,568,991 | 1,483,095 | 1,568,991 | 1,483,095 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,615 | 1,105,719 | 1,191,615 | 1,105,719 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,431 | 10,541 | 95,431 | 10,541 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,437 | 10,547 | 95,437 | 10,547 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,960,130,060 | 8,943,319,488 | 89,601.30 | 89,433.19 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,431,055 | 22,345,304 | 700,970.47 | 698,290.75 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,710,696 | 2,624,800 | 2,710,696 | 2,624,800 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,710,696 | 2,624,800 | 2,710,696 | 2,624,800 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 180,033 | 94,137 | 180,033 | 94,137 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 180,008 | 94,112 | 180,008 | 94,112 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,709,392 | 2,623,496 | 2,709,392 | 2,623,496 |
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
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,573,229 | 1,487,028 | 49,163.41 | 46,469.62 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 473,671 | 387,467 | 473,671 | 387,467 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 363,164 | 276,960 | 363,164 | 276,960 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 96,101 | 10,989 | 96,101 | 10,989 |
| rtree | stable | 100 | len | 1 / call | 1 | 96,107 | 10,995 | 96,107 | 10,995 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,231,741 | 3,145,764 | 32,317.41 | 31,457.64 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,301,732 | 1,215,531 | 40,679.12 | 37,985.34 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 361,420 | 275,167 | 361,420 | 275,167 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 361,420 | 275,167 | 361,420 | 275,167 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 182,927 | 96,723 | 182,927 | 96,723 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 182,731 | 96,478 | 182,731 | 96,478 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 361,697 | 275,493 | 361,697 | 275,493 |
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
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,453,436 | 3,367,339 | 107,919.88 | 105,229.34 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,109,650 | 1,023,532 | 1,109,650 | 1,023,532 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,106,350 | 1,020,232 | 1,106,350 | 1,020,232 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 96,335 | 11,109 | 96,335 | 11,109 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 96,341 | 11,115 | 96,341 | 11,115 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 569,617,659 | 567,894,913 | 56,961.77 | 56,789.49 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,278,172 | 5,192,075 | 164,942.88 | 162,252.34 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 939,476 | 853,213 | 939,476 | 853,213 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 939,476 | 853,213 | 939,476 | 853,213 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 182,730 | 96,612 | 182,730 | 96,612 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 182,760 | 96,497 | 182,760 | 96,497 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 939,446 | 853,328 | 939,446 | 853,328 |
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
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,898,093 | 3,811,996 | 121,815.41 | 119,124.88 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,731,018 | 1,644,900 | 1,731,018 | 1,644,900 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,276,383 | 1,190,265 | 1,276,383 | 1,190,265 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,335 | 11,109 | 96,335 | 11,109 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,341 | 11,115 | 96,341 | 11,115 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,233,433,428 | 9,216,541,498 | 92,334.33 | 92,165.41 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,873,553 | 19,787,456 | 621,048.53 | 618,358 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,248,599 | 2,162,336 | 2,248,599 | 2,162,336 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,248,599 | 2,162,336 | 2,248,599 | 2,162,336 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 182,905 | 96,787 | 182,905 | 96,787 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 183,156 | 96,893 | 183,156 | 96,893 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,249,730 | 2,163,612 | 2,249,730 | 2,163,612 |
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
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 2,424,043 | 2,338,269 | 24,240.43 | 23,382.69 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,559,886 | 1,474,112 | 48,746.44 | 46,066 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,883 | 6,493 | 91,883 | 6,493 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 294,631 | 209,388 | 9,207.22 | 6,543.38 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 382,867 | 297,624 | 11,964.59 | 9,300.75 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,981,185 | 4,893,539 | 49,811.85 | 48,935.39 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,813,487 | 4,727,724 | 48,134.87 | 47,277.24 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,626,904 | 2,539,144 | 26,269.04 | 25,391.44 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,995,487 | 2,909,713 | 29,954.87 | 29,097.13 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,376,802 | 1,291,173 | 43,025.06 | 40,349.16 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,829,543 | 1,743,914 | 57,173.22 | 54,497.31 |
| set | retained | 100 | find-first | 1 / keys | 1 | 110,068 | 24,794 | 110,068 | 24,794 |
| set | retained | 100 | find-last | 100 / keys | 1 | 162,155 | 76,881 | 1,621.55 | 768.81 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 162,243 | 76,969 | 1,622.43 | 769.69 |
| set | retained | 100 | first | 1 / call | 1 | 110,469 | 25,195 | 110,469 | 25,195 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 161,478 | 76,204 | 1,614.78 | 762.04 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 162,169 | 76,895 | 1,621.69 | 768.95 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,797,321 | 4,709,648 | 47,973.21 | 47,096.48 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 294,440 | 209,197 | 9,201.25 | 6,537.41 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 382,260 | 297,017 | 11,945.62 | 9,281.78 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,358,844 | 1,273,101 | 42,463.88 | 39,784.41 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,811,862 | 1,726,119 | 56,620.69 | 53,941.22 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 213,169 | 127,395 | 213,169 | 127,395 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,638,218 | 2,550,458 | 26,382.18 | 25,504.58 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,943,427 | 2,857,653 | 29,434.27 | 28,576.53 |
| set | retained | 100 | is-empty | 1 / call | 1 | 95,307 | 10,417 | 95,307 | 10,417 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 120,882 | 35,608 | 4,835.28 | 1,424.32 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 163,355 | 78,081 | 1,633.55 | 780.81 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 124,010 | 38,736 | 3,875.31 | 1,210.50 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 131,509 | 46,235 | 4,109.66 | 1,444.84 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 170,160 | 84,886 | 1,701.60 | 848.86 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 126,604 | 41,330 | 3,956.38 | 1,291.56 |
| set | retained | 100 | last | 1 / call | 1 | 114,251 | 28,977 | 114,251 | 28,977 |
| set | retained | 100 | len | 1 / call | 1 | 95,316 | 10,426 | 95,316 | 10,426 |
| set | retained | 100 | new-empty | 1 / call | 1 | 255,898 | 168,623 | 255,898 | 168,623 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,331,018 | 2,245,244 | 72,844.31 | 70,163.88 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,331,239 | 2,245,465 | 72,851.22 | 70,170.78 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,541,992 | 4,456,416 | 45,419.92 | 44,564.16 |
| set | retained | 100 | range-empty | 1 / call | 1 | 110,117 | 24,843 | 110,117 | 24,843 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 135,896 | 50,622 | 4,246.75 | 1,581.94 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 141,773 | 56,499 | 4,430.41 | 1,765.59 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 135,460 | 50,186 | 4,233.12 | 1,568.31 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 141,987 | 56,713 | 4,437.09 | 1,772.28 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 708,487 | 622,744 | 22,140.22 | 19,460.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,323,326 | 2,237,583 | 72,603.94 | 69,924.47 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,497,400 | 3,411,626 | 34,974 | 34,116.26 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 707,833 | 622,090 | 22,119.78 | 19,440.31 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,331,722 | 2,245,979 | 72,866.31 | 70,186.84 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,376,638 | 1,291,009 | 43,019.94 | 40,344.03 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,829,379 | 1,743,750 | 57,168.09 | 54,492.19 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 239,431 | 154,157 | 2,394.31 | 1,541.57 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 123,207 | 37,933 | 3,850.22 | 1,185.41 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 125,667 | 40,393 | 3,927.09 | 1,262.28 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,434,803 | 7,347,043 | 74,348.03 | 73,470.43 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,283,388 | 9,111,840 | 46,416.94 | 45,559.20 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 191,141 | 105,867 | 191,141 | 105,867 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,692,334 | 6,607,060 | 669.23 | 660.71 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 191,123 | 105,849 | 191,123 | 105,849 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,692,314 | 6,607,040 | 669.23 | 660.70 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 399,702,803 | 398,845,074 | 39,970.28 | 39,884.51 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,617,329 | 1,531,555 | 50,541.53 | 47,861.09 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 92,003 | 6,613 | 92,003 | 6,613 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 492,510 | 407,381 | 15,390.94 | 12,730.66 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 769,904 | 684,775 | 24,059.50 | 21,399.22 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 503,622,783 | 503,535,110 | 50,362.28 | 50,353.51 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 509,068,811 | 508,211,082 | 50,906.88 | 50,821.11 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 257,094,741 | 257,006,981 | 25,709.47 | 25,700.70 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 324,470,554 | 323,612,814 | 32,447.06 | 32,361.28 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,692,679 | 1,606,905 | 52,896.22 | 50,215.78 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,277,715 | 2,191,941 | 71,178.59 | 68,498.16 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 191,089 | 105,815 | 191,089 | 105,815 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,672,195 | 6,586,921 | 667.22 | 658.69 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,672,283 | 6,587,009 | 667.23 | 658.70 |
| set | retained | 10,000 | first | 1 / call | 1 | 191,490 | 106,216 | 191,490 | 106,216 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,661,498 | 6,576,224 | 666.15 | 657.62 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,721,589 | 6,636,315 | 672.16 | 663.63 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 495,048,356 | 494,960,683 | 49,504.84 | 49,496.07 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 492,703 | 407,574 | 15,396.97 | 12,736.69 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 769,681 | 684,552 | 24,052.53 | 21,392.25 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,696,258 | 1,610,629 | 53,008.06 | 50,332.16 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,266,454 | 2,180,825 | 70,826.69 | 68,150.78 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 546,510 | 460,736 | 546,510 | 460,736 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 257,010,188 | 256,922,428 | 25,701.02 | 25,692.24 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 327,058,646 | 326,200,906 | 32,705.86 | 32,620.09 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 95,427 | 10,537 | 95,427 | 10,537 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 456,416 | 371,142 | 14,263 | 11,598.19 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,782,175 | 6,696,901 | 678.22 | 669.69 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 285,330 | 200,056 | 8,916.56 | 6,251.75 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 487,383 | 402,109 | 15,230.72 | 12,565.91 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,102,193 | 7,016,919 | 710.22 | 701.69 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 478,461 | 393,187 | 14,951.91 | 12,287.09 |
| set | retained | 10,000 | last | 1 / call | 1 | 382,876 | 297,602 | 382,876 | 297,602 |
| set | retained | 10,000 | len | 1 / call | 1 | 95,436 | 10,546 | 95,436 | 10,546 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 255,898 | 168,623 | 255,898 | 168,623 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,581,488 | 2,495,714 | 80,671.50 | 77,991.06 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,668,480 | 2,582,706 | 83,390 | 80,709.56 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 494,380,790 | 492,666,752 | 49,438.08 | 49,266.68 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 356,037 | 270,763 | 356,037 | 270,763 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 456,131 | 370,857 | 14,254.09 | 11,589.28 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 482,837 | 397,563 | 15,088.66 | 12,423.84 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 455,741 | 370,467 | 14,241.91 | 11,577.09 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 482,397 | 397,123 | 15,074.91 | 12,410.09 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,243,012 | 1,157,383 | 38,844.12 | 36,168.22 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,581,972 | 2,496,343 | 80,686.62 | 78,010.72 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 450,089,088 | 449,231,359 | 45,008.91 | 44,923.14 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,242,390 | 1,156,761 | 38,824.69 | 36,148.78 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,590,328 | 2,504,699 | 80,947.75 | 78,271.84 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,732,730 | 1,646,956 | 54,147.81 | 51,467.38 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,287,658 | 2,201,884 | 71,489.31 | 68,808.88 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,411,951 | 14,326,677 | 1,441.20 | 1,432.67 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 284,527 | 199,253 | 8,891.47 | 6,226.66 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 477,302 | 392,028 | 14,915.69 | 12,250.88 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 762,576,280 | 762,488,520 | 76,257.63 | 76,248.85 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 952,302,761 | 950,587,281 | 47,615.14 | 47,529.36 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 194,338 | 109,064 | 194,338 | 109,064 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,575,918 | 65,490,644 | 655.76 | 654.91 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 194,320 | 109,046 | 194,320 | 109,046 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,575,898 | 65,490,624 | 655.76 | 654.91 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 4,661,982,337 | 4,653,576,496 | 46,619.82 | 46,535.76 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,724,986 | 1,639,212 | 53,905.81 | 51,225.38 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 92,003 | 6,613 | 92,003 | 6,613 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 537,452 | 452,323 | 16,795.38 | 14,135.09 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 763,472 | 678,343 | 23,858.50 | 21,198.22 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,156,412,186 | 5,156,324,530 | 51,564.12 | 51,563.25 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,357,979,770 | 5,349,573,929 | 53,579.80 | 53,495.74 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,606,646,398 | 2,606,558,638 | 26,066.46 | 26,065.59 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,517,454,210 | 3,509,048,358 | 35,174.54 | 35,090.48 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,089,574 | 2,003,800 | 65,299.19 | 62,618.75 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,440,890 | 2,355,116 | 76,277.81 | 73,597.38 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 194,286 | 109,012 | 194,286 | 109,012 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,375,779 | 65,290,505 | 653.76 | 652.91 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,375,867 | 65,290,593 | 653.76 | 652.91 |
| set | retained | 100,000 | first | 1 / call | 1 | 194,687 | 109,413 | 194,687 | 109,413 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,275,082 | 65,189,808 | 652.75 | 651.90 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,875,173 | 65,789,899 | 658.75 | 657.90 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,995,045,663 | 4,994,957,990 | 49,950.46 | 49,949.58 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 537,645 | 452,516 | 16,801.41 | 14,141.12 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 763,249 | 678,120 | 23,851.53 | 21,191.25 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,094,743 | 2,009,114 | 65,460.72 | 62,784.81 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,432,450 | 2,346,821 | 76,014.06 | 73,338.16 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 545,472 | 459,698 | 545,472 | 459,698 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,606,246,132 | 2,606,158,372 | 26,062.46 | 26,061.58 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,556,039,298 | 3,547,633,446 | 35,560.39 | 35,476.33 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 95,427 | 10,537 | 95,427 | 10,537 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 532,928 | 447,654 | 16,654 | 13,989.19 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,475,759 | 66,390,485 | 664.76 | 663.90 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 368,946 | 283,672 | 11,529.56 | 8,864.75 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 498,912 | 413,638 | 15,591 | 12,926.19 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,653,023 | 69,567,749 | 696.53 | 695.68 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 501,826 | 416,552 | 15,682.06 | 13,017.25 |
| set | retained | 100,000 | last | 1 / call | 1 | 402,837 | 317,563 | 402,837 | 317,563 |
| set | retained | 100,000 | len | 1 / call | 1 | 95,436 | 10,546 | 95,436 | 10,546 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 255,898 | 168,623 | 255,898 | 168,623 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,788,288 | 2,702,514 | 87,134 | 84,453.56 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,292,718 | 3,206,944 | 102,897.44 | 100,217 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,056,452,371 | 6,039,653,559 | 60,564.52 | 60,396.54 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 355,705 | 270,431 | 355,705 | 270,431 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 539,923 | 454,649 | 16,872.59 | 14,207.78 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 587,988 | 502,714 | 18,374.62 | 15,709.81 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 539,459 | 454,185 | 16,858.09 | 14,193.28 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 587,607 | 502,333 | 18,362.72 | 15,697.91 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,222,308 | 1,136,679 | 38,197.12 | 35,521.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,793,283 | 2,707,654 | 87,290.09 | 84,614.19 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,121,456,653 | 5,113,050,812 | 51,214.57 | 51,130.51 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,221,686 | 1,136,057 | 38,177.69 | 35,501.78 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,801,635 | 2,716,006 | 87,551.09 | 84,875.19 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,133,017 | 2,047,243 | 66,656.78 | 63,976.34 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,456,449 | 2,370,675 | 76,764.03 | 74,083.59 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,775,535 | 142,690,261 | 1,427.76 | 1,426.90 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 368,143 | 282,869 | 11,504.47 | 8,839.66 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 500,667 | 415,393 | 15,645.84 | 12,981.03 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,706,484,875 | 7,706,397,115 | 77,064.85 | 77,063.97 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,811,881,415 | 9,795,069,711 | 49,059.41 | 48,975.35 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 199,661 | 114,048 | 199,661 | 114,048 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 255,171 | 169,558 | 2,551.71 | 1,695.58 |
| set | stable | 100 | any-first | 1 / keys | 1 | 199,643 | 114,030 | 199,643 | 114,030 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 255,151 | 169,538 | 2,551.51 | 1,695.38 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,856,666 | 2,770,553 | 28,566.66 | 27,705.53 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,907,759 | 1,821,646 | 59,617.47 | 56,926.44 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 172,826 | 87,214 | 172,826 | 87,214 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 603,925 | 518,332 | 18,872.66 | 16,197.88 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 692,161 | 606,568 | 21,630.03 | 18,955.25 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,456,770 | 5,368,763 | 54,567.70 | 53,687.63 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,300,022 | 5,213,909 | 53,000.22 | 52,139.09 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,939,805 | 2,851,684 | 29,398.05 | 28,516.84 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,012,741 | 3,926,628 | 40,127.41 | 39,266.28 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,762,217 | 1,676,238 | 55,069.28 | 52,382.44 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,053,015 | 1,967,036 | 64,156.72 | 61,469.88 |
| set | stable | 100 | find-first | 1 / keys | 1 | 199,609 | 113,996 | 199,609 | 113,996 |
| set | stable | 100 | find-last | 100 / keys | 1 | 254,832 | 169,219 | 2,548.32 | 1,692.19 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 254,920 | 169,307 | 2,549.20 | 1,693.07 |
| set | stable | 100 | first | 1 / call | 1 | 200,010 | 114,397 | 200,010 | 114,397 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 254,155 | 168,542 | 2,541.55 | 1,685.42 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 254,846 | 169,233 | 2,548.46 | 1,692.33 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,261,757 | 5,173,745 | 52,617.57 | 51,737.45 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 603,734 | 518,141 | 18,866.69 | 16,191.91 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 691,554 | 605,961 | 21,611.06 | 18,936.28 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,744,259 | 1,658,166 | 54,508.09 | 51,817.69 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,035,334 | 1,949,241 | 63,604.19 | 60,913.78 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 382,709 | 296,596 | 382,709 | 296,596 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,951,119 | 2,862,998 | 29,511.19 | 28,629.98 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,960,289 | 3,874,176 | 39,602.89 | 38,741.76 |
| set | stable | 100 | is-empty | 1 / call | 1 | 96,130 | 11,018 | 96,130 | 11,018 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 211,207 | 125,594 | 8,448.28 | 5,023.76 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 256,032 | 170,419 | 2,560.32 | 1,704.19 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 214,335 | 128,722 | 6,697.97 | 4,022.56 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 221,834 | 136,221 | 6,932.31 | 4,256.91 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 262,837 | 177,224 | 2,628.37 | 1,772.24 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 216,929 | 131,316 | 6,779.03 | 4,103.62 |
| set | stable | 100 | last | 1 / call | 1 | 203,792 | 118,179 | 203,792 | 118,179 |
| set | stable | 100 | len | 1 / call | 1 | 96,139 | 11,027 | 96,139 | 11,027 |
| set | stable | 100 | new-empty | 1 / call | 1 | 410,512 | 323,015 | 410,512 | 323,015 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,811,188 | 2,725,075 | 87,849.62 | 85,158.59 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,809,354 | 2,723,241 | 87,792.31 | 85,101.28 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,176,893 | 5,090,967 | 51,768.93 | 50,909.67 |
| set | stable | 100 | range-empty | 1 / call | 1 | 199,658 | 114,045 | 199,658 | 114,045 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 227,005 | 141,392 | 7,093.91 | 4,418.50 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 232,878 | 147,265 | 7,277.44 | 4,602.03 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 226,565 | 140,952 | 7,080.16 | 4,404.75 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 233,092 | 147,479 | 7,284.12 | 4,608.72 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 91,936 | 6,824 | 91,936 | 6,824 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,016,878 | 930,785 | 31,777.44 | 29,087.03 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,803,518 | 2,717,425 | 87,609.94 | 84,919.53 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,142,071 | 4,055,958 | 41,420.71 | 40,559.58 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,016,224 | 930,131 | 31,757 | 29,066.59 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,811,914 | 2,725,821 | 87,872.31 | 85,181.91 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,762,042 | 1,676,063 | 55,063.81 | 52,376.97 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,052,840 | 1,966,861 | 64,151.25 | 61,464.41 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 332,108 | 246,495 | 3,321.08 | 2,464.95 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 213,532 | 127,919 | 6,672.88 | 3,997.47 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 215,992 | 130,379 | 6,749.75 | 4,074.34 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,450,831 | 8,362,710 | 84,508.31 | 83,627.10 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,662,322 | 10,490,096 | 53,311.61 | 52,450.48 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 204,404 | 118,791 | 204,404 | 118,791 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,126,637 | 7,041,024 | 712.66 | 704.10 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 204,386 | 118,773 | 204,386 | 118,773 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,126,617 | 7,041,004 | 712.66 | 704.10 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 459,858,211 | 458,997,081 | 45,985.82 | 45,899.71 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,949,064 | 1,862,951 | 60,908.25 | 58,217.22 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 172,946 | 87,334 | 172,946 | 87,334 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 913,392 | 827,913 | 28,543.50 | 25,872.28 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,190,786 | 1,105,307 | 37,212.06 | 34,540.84 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 601,701,619 | 601,613,607 | 60,170.16 | 60,161.36 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 606,032,522 | 605,171,392 | 60,603.25 | 60,517.14 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 302,923,556 | 302,835,435 | 30,292.36 | 30,283.54 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 474,270,474 | 473,409,344 | 47,427.05 | 47,340.93 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,189,688 | 2,103,575 | 68,427.75 | 65,736.72 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 2,777,013 | 2,690,900 | 86,781.66 | 84,090.62 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 204,352 | 118,739 | 204,352 | 118,739 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,106,498 | 7,020,885 | 710.65 | 702.09 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,106,586 | 7,020,973 | 710.66 | 702.10 |
| set | stable | 10,000 | first | 1 / call | 1 | 204,753 | 119,140 | 204,753 | 119,140 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,095,801 | 7,010,188 | 709.58 | 701.02 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,155,892 | 7,070,279 | 715.59 | 707.03 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 592,679,992 | 592,591,980 | 59,268.00 | 59,259.20 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 913,585 | 828,106 | 28,549.53 | 25,878.31 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,190,563 | 1,105,084 | 37,205.09 | 34,533.88 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,193,278 | 2,107,299 | 68,539.94 | 65,853.09 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 2,765,763 | 2,679,784 | 86,430.09 | 83,743.25 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 479,538 | 393,425 | 479,538 | 393,425 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 302,836,779 | 302,748,658 | 30,283.68 | 30,274.87 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 476,864,312 | 476,003,182 | 47,686.43 | 47,600.32 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 96,475 | 11,249 | 96,475 | 11,249 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 231,247 | 145,634 | 7,226.47 | 4,551.06 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,216,478 | 7,130,865 | 721.65 | 713.09 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 219,377 | 133,764 | 6,855.53 | 4,180.12 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 262,214 | 176,601 | 8,194.19 | 5,518.78 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,561,832 | 7,476,219 | 756.18 | 747.62 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 252,508 | 166,895 | 7,890.88 | 5,215.47 |
| set | stable | 10,000 | last | 1 / call | 1 | 236,139 | 150,526 | 236,139 | 150,526 |
| set | stable | 10,000 | len | 1 / call | 1 | 96,484 | 11,258 | 96,484 | 11,258 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 410,733 | 323,135 | 410,733 | 323,135 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,143,145 | 3,057,032 | 98,223.28 | 95,532.25 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,231,365 | 3,145,252 | 100,980.16 | 98,289.12 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 591,886,168 | 590,167,638 | 59,188.62 | 59,016.76 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 209,300 | 123,687 | 209,300 | 123,687 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 230,962 | 145,349 | 7,217.56 | 4,542.16 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 257,434 | 171,821 | 8,044.81 | 5,369.41 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 230,338 | 144,725 | 7,198.06 | 4,522.66 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 256,994 | 171,381 | 8,031.06 | 5,355.66 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 92,161 | 6,935 | 92,161 | 6,935 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,663,008 | 1,577,029 | 51,969 | 49,282.16 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,143,640 | 3,057,661 | 98,238.75 | 95,551.91 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 527,260,779 | 526,399,649 | 52,726.08 | 52,639.96 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,662,386 | 1,576,407 | 51,949.56 | 49,262.72 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,151,996 | 3,066,017 | 98,499.88 | 95,813.03 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,229,739 | 2,143,626 | 69,679.34 | 66,988.31 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,786,956 | 2,700,843 | 87,092.38 | 84,401.34 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,846,254 | 14,760,641 | 1,484.63 | 1,476.06 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 218,574 | 132,961 | 6,830.44 | 4,155.03 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 251,349 | 165,736 | 7,854.66 | 5,179.25 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 913,695,708 | 913,607,587 | 91,369.57 | 91,360.76 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,155,501,598 | 1,153,779,338 | 57,775.08 | 57,688.97 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 207,601 | 121,988 | 207,601 | 121,988 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,145,437 | 69,059,824 | 691.45 | 690.60 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 207,583 | 121,970 | 207,583 | 121,970 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,145,417 | 69,059,804 | 691.45 | 690.60 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 5,278,742,508 | 5,270,303,434 | 52,787.43 | 52,703.03 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 2,022,072 | 1,935,959 | 63,189.75 | 60,498.72 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 172,946 | 87,334 | 172,946 | 87,334 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,038,334 | 952,855 | 32,447.94 | 29,776.72 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,184,354 | 1,098,875 | 37,011.06 | 34,339.84 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,203,361,942 | 6,203,273,925 | 62,033.62 | 62,032.74 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,148,804,243 | 6,140,365,169 | 61,488.04 | 61,403.65 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,130,674,148 | 3,130,586,027 | 31,306.74 | 31,305.86 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,835,500,899 | 4,827,061,825 | 48,355.01 | 48,270.62 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,586,583 | 2,500,470 | 80,830.72 | 78,139.69 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,940,188 | 2,854,075 | 91,880.88 | 89,189.84 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 207,549 | 121,936 | 207,549 | 121,936 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,945,298 | 68,859,685 | 689.45 | 688.60 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,945,386 | 68,859,773 | 689.45 | 688.60 |
| set | stable | 100,000 | first | 1 / call | 1 | 207,950 | 122,337 | 207,950 | 122,337 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,844,601 | 68,758,988 | 688.45 | 687.59 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,444,692 | 69,359,079 | 694.45 | 693.59 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,037,835,243 | 6,037,747,231 | 60,378.35 | 60,377.47 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,038,527 | 953,048 | 32,453.97 | 29,782.75 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,184,131 | 1,098,652 | 37,004.09 | 34,332.88 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,591,763 | 2,505,784 | 80,992.59 | 78,305.75 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,931,759 | 2,845,780 | 91,617.47 | 88,930.62 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 478,500 | 392,387 | 478,500 | 392,387 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,130,305,188 | 3,130,217,067 | 31,303.05 | 31,302.17 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,873,940,441 | 4,865,501,367 | 48,739.40 | 48,655.01 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 96,475 | 11,249 | 96,475 | 11,249 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 227,759 | 142,146 | 7,117.47 | 4,442.06 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,045,278 | 69,959,665 | 700.45 | 699.60 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 222,993 | 137,380 | 6,968.53 | 4,293.12 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 272,226 | 186,613 | 8,507.06 | 5,831.66 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,494,171 | 73,408,558 | 734.94 | 734.09 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 275,140 | 189,527 | 8,598.12 | 5,922.72 |
| set | stable | 100,000 | last | 1 / call | 1 | 255,367 | 169,754 | 255,367 | 169,754 |
| set | stable | 100,000 | len | 1 / call | 1 | 96,484 | 11,258 | 96,484 | 11,258 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 410,733 | 323,135 | 410,733 | 323,135 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,336,198 | 3,250,085 | 104,256.19 | 101,565.16 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,885,310 | 3,799,197 | 121,415.94 | 118,724.91 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,126,441,045 | 7,109,599,021 | 71,264.41 | 71,095.99 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 208,968 | 123,355 | 208,968 | 123,355 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 234,754 | 149,141 | 7,336.06 | 4,660.66 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 281,126 | 195,513 | 8,785.19 | 6,109.78 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 234,056 | 148,443 | 7,314.25 | 4,638.84 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 280,703 | 195,090 | 8,771.97 | 6,096.56 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 92,161 | 6,935 | 92,161 | 6,935 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,642,304 | 1,556,325 | 51,322 | 48,635.16 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,341,204 | 3,255,225 | 104,412.62 | 101,725.78 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,904,068,662 | 5,895,629,588 | 59,040.69 | 58,956.30 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,641,682 | 1,555,703 | 51,302.56 | 48,615.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,349,556 | 3,263,577 | 104,673.62 | 101,986.78 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,630,026 | 2,543,913 | 82,188.31 | 79,497.28 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,955,747 | 2,869,634 | 92,367.09 | 89,676.06 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,345,054 | 146,259,441 | 1,463.45 | 1,462.59 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 222,190 | 136,577 | 6,943.44 | 4,268.03 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 273,981 | 188,368 | 8,561.91 | 5,886.50 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 9,335,126,941 | 9,335,038,820 | 93,351.27 | 93,350.39 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,712,150,774 | 11,695,272,626 | 58,560.75 | 58,476.36 |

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
- Archived raw-file SHA-256: `6c3724528a6262fc1c2b573757bb3890197f02170b8ddafe08c229568fdcf55c` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,028,801 | `e25d819ae1f2c7bfd368ac42fe57f0548598168fcdbf47b6579113b3d4f1f8f6` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,028,846 | `b6898a102a8b3b954ffe7154ea664aa16b0ab4fefb92639d1c273e5a33c9a6fa` |
| [blob-retained](artifacts/blob-retained.wasm) | 982,345 | `d0ec5c9eca359cb4d5ae9b60313c542372a68344bc5d4a5cb36ce19179be00ef` |
| [blob-stable](artifacts/blob-stable.wasm) | 982,369 | `84ecbbf37f9f748f11eb4fcd97dd8b98361cfd0f47f245dff18d099ef8192771` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,027,280 | `460a0fe006f9ae051a0fb68e9913223d4954570b9b44fa0748e7144726478614` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,027,333 | `e1f856870b779439b94e2721167fcaeb9e5bb2bf5192ac754410777218b0c864` |
| [cell-retained](artifacts/cell-retained.wasm) | 981,165 | `9bae324702a07a33730e5d660552516e48d4f32700159343e17ded06cf10a9a0` |
| [cell-stable](artifacts/cell-stable.wasm) | 981,210 | `f635fe532882803d7582a8452142a15a629c6177e4c6e316f9aeb147592307c5` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,028,550 | `7cc859d5d095c6fd9e32f4f77a2d6bad957c79a6182cdf0b47f57d675b5ef116` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,028,595 | `a4ffa3f1d4a1f99f7af00c487eb05c2a7fb30663d60e838391265425e706aa9e` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,084,446 | `f4fddff103332d7a20760439198d91a4690528fc574f3b710df59255d912861d` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,084,499 | `50f9aaa297cdabaa06f44b400ac0b635bacc276d2e35ff244be7df115d21a8cc` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,066,157 | `199152bac10c6ed84d3f4b26811cfec3565c0b2b43218caaecdb2744a5be27eb` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,066,210 | `e27a4fde4b4174371bceeaaf6332aaa5506fa912fd4e2f24aaa8db2af6e83160` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,025,321 | `b82985acc07846e7e58ee32eb8db07d67860fe09c67648f43f2bd1e2197ae3ca` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,025,366 | `9f3efe48fc50c718137065d556291add2ba68d2498a891c8971ee2d52a277b64` |
| [map-retained](artifacts/map-retained.wasm) | 1,246,277 | `807a742dc546615b13450496ea722ed314a22cd7de6e5cfe6fa9ca85259c30ae` |
| [map-stable](artifacts/map-stable.wasm) | 1,245,285 | `ad272c7744d90c1b4d41711dc02045246b7c232cf2589676dda1a5446d4c4782` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,084,392 | `e38598b6a4c87d0ab9347d75ea7280f30d4c9e4bf64a5529d7859c2ce39a0012` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,084,447 | `497c1fdaab1257652ec1e520de1dc43b83ede3c525457164cad77a51145c4bfd` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,081,238 | `0a54b6ecea4c4d3df9296556b1ec59675f7e1162dc24c952b4202b94d78bcaa6` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,081,291 | `4b98d10e60b07e656af1cbc0f16a2b12ee1dff0728a539d8204c31217fbf2020` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,008,032 | `340847789437edd4e32f91b0b4a887be1b4a37d8b438229b1a0fd73a5cc3f9fa` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,008,056 | `5344c8a878b323f3d0a457b545ce1116251a06b33cd1a5202a2bf2d91a2d4156` |
| [set-retained](artifacts/set-retained.wasm) | 1,171,239 | `9f95e5bde4b826a6e53a3a02a13f11cd404095b05775fb95f29e782c90b042a8` |
| [set-stable](artifacts/set-stable.wasm) | 1,171,311 | `b5be7000c65644ebd01f81c93fc888aeac7622187ce6f5eecd27015e34c0212b` |
