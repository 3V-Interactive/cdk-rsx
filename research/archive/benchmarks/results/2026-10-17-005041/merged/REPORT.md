# cdk-rsx collection API benchmark — 2026-10-17 00:54:03 UTC

Full default matrix: 2,004 cases, 6,012 verified samples, 22,050 measured canister messages; 3 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

Raw verified outputs and per-message snapshots: [api.json](api.json). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

## Measurement boundaries

performance_counter(0). Body includes root scope admission/finalization; inner includes module field access, collection operation, output allocation/checksum. Candid decoding/encoding, request construction, snapshot control, preparation, verification and memory queries excluded. Read workloads execute as updates with immutable scoped access.

Each row reports the median of measured totals, and divides that median by the declared number of units. Operations that stream or clear in several bounded messages sum those measured messages. Setup and verification are outside the timed samples. `populate` measures construction of the initial population; it does not imply separate timing of every constructor. The raw run records its setup and output checks. Cell and Blob sizes denote bytes; other collection sizes denote entries unless the case unit says otherwise.

Wasm/stable figures are committed IC capacities. Store counters are separately named and may overlap; do not add allocated, reserved and pooled bytes. Net means after minus before, including negative changes. The maximum observed committed snapshot samples message boundaries; it is **not an intra-call memory peak**. Allocation traffic, temporary peak heap, dirty pages and billed cycles are **unavailable** unless explicitly recorded by the runner. No absent metric is zero-filled. One trial supplies no repeatability evidence; repeated deterministic trials do not cover other payload types or key distributions.

This is the current RSX API suite. It does not establish a comparison with mo:fast or upstream stable structures; such comparisons require matched workloads and recorded reference runs.

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 324,829 | 239,311 | 10,150.91 | 7,478.47 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 179,378 | 93,860 | 179,378 | 93,860 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 97,284 | 11,838 | 97,284 | 11,838 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 173,701 | 88,255 | 5,428.16 | 2,757.97 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 99,206 | 13,760 | 99,206 | 13,760 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 97,512 | 12,066 | 97,512 | 12,066 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 97,166 | 11,720 | 97,166 | 11,720 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 125,063 | 39,617 | 2,452.22 | 776.80 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 149,943 | 64,497 | 1,499.43 | 644.97 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 125,056 | 39,610 | 2,452.08 | 776.67 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 149,936 | 64,490 | 1,499.36 | 644.90 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 125,085 | 39,639 | 2,452.65 | 777.24 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 149,965 | 64,519 | 1,499.65 | 645.19 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 98,030 | 12,584 | 98,030 | 12,584 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 114,658 | 29,212 | 3,583.06 | 912.88 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 148,276 | 62,830 | 1,482.76 | 628.30 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 114,121 | 28,675 | 3,566.28 | 896.09 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 104,180 | 18,734 | 3,255.62 | 585.44 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 98,946 | 13,500 | 98,946 | 13,500 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 98,661 | 13,215 | 98,661 | 13,215 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 147,930 | 62,484 | 1,479.30 | 624.84 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 114,077 | 28,631 | 3,564.91 | 894.72 |
| append-log | retained | 100 | len | 1 / call | 1 | 97,175 | 11,729 | 97,175 | 11,729 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 97,284 | 11,838 | 97,284 | 11,838 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 661,581 | 576,183 | 6,615.81 | 5,761.83 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 222,387 | 136,869 | 2,223.87 | 1,368.69 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 189,196 | 103,678 | 5,912.38 | 3,239.94 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,733 | 10,215 | 95,733 | 10,215 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 179,004 | 93,486 | 179,004 | 93,486 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 96,885 | 11,439 | 96,885 | 11,439 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 103,833 | 18,387 | 3,244.78 | 574.59 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,396 | 14,950 | 12,549.50 | 1,868.75 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 486,116 | 400,598 | 15,191.12 | 12,518.69 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 349,845 | 264,327 | 349,845 | 264,327 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 97,284 | 11,838 | 97,284 | 11,838 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 349,817 | 264,371 | 10,931.78 | 8,261.59 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 179,568 | 94,122 | 179,568 | 94,122 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 97,512 | 12,066 | 97,512 | 12,066 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 97,286 | 11,840 | 97,286 | 11,840 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,739,485 | 2,654,039 | 547.79 | 530.70 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,379,205 | 5,293,759 | 537.92 | 529.38 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,739,478 | 2,654,032 | 547.79 | 530.70 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,379,198 | 5,293,752 | 537.92 | 529.38 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,739,507 | 2,654,061 | 547.79 | 530.71 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,379,227 | 5,293,781 | 537.92 | 529.38 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 98,030 | 12,584 | 98,030 | 12,584 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 195,020 | 109,574 | 6,094.38 | 3,424.19 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,288,438 | 5,202,992 | 528.84 | 520.30 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 114,121 | 28,675 | 3,566.28 | 896.09 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 184,455 | 99,009 | 5,764.22 | 3,094.03 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 179,308 | 93,862 | 179,308 | 93,862 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 179,023 | 93,577 | 179,023 | 93,577 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,179,192 | 5,093,746 | 517.92 | 509.37 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 194,439 | 108,993 | 6,076.22 | 3,406.03 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 97,295 | 11,849 | 97,295 | 11,849 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 97,284 | 11,838 | 97,284 | 11,838 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,740,305 | 51,032,467 | 5,274.03 | 5,103.25 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 280,664 | 195,146 | 1,096.34 | 762.29 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 192,177 | 106,659 | 6,005.53 | 3,333.09 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,733 | 10,215 | 95,733 | 10,215 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 179,004 | 93,486 | 179,004 | 93,486 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 96,885 | 11,439 | 96,885 | 11,439 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 184,108 | 98,662 | 5,753.38 | 3,083.19 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 180,396 | 94,950 | 22,549.50 | 11,868.75 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 646,516 | 560,998 | 20,203.62 | 17,531.19 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 339,378 | 253,860 | 339,378 | 253,860 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 97,284 | 11,838 | 97,284 | 11,838 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,400,677 | 1,315,231 | 43,771.16 | 41,100.97 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 259,930 | 174,484 | 259,930 | 174,484 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 97,512 | 12,066 | 97,512 | 12,066 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 97,286 | 11,840 | 97,286 | 11,840 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,262,611 | 26,177,165 | 525.24 | 523.53 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,505,039 | 52,419,593 | 525.05 | 524.20 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,262,604 | 26,177,158 | 525.24 | 523.53 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,505,032 | 52,419,586 | 525.05 | 524.20 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,262,633 | 26,177,187 | 525.24 | 523.53 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,505,061 | 52,419,615 | 525.05 | 524.20 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 98,030 | 12,584 | 98,030 | 12,584 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 275,382 | 189,936 | 8,605.69 | 5,935.50 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,604,272 | 51,518,826 | 516.04 | 515.19 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 114,121 | 28,675 | 3,566.28 | 896.09 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,376 | 178,930 | 8,261.75 | 5,591.56 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 259,670 | 174,224 | 259,670 | 174,224 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 259,385 | 173,939 | 259,385 | 173,939 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,505,026 | 50,419,580 | 505.05 | 504.20 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 274,801 | 189,355 | 8,587.53 | 5,917.34 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 97,295 | 11,849 | 97,295 | 11,849 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 97,284 | 11,838 | 97,284 | 11,838 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 557,485,563 | 540,749,085 | 5,574.86 | 5,407.49 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 364,040 | 278,522 | 1,422.03 | 1,087.98 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 272,599 | 187,081 | 8,518.72 | 5,846.28 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,733 | 10,215 | 95,733 | 10,215 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 179,004 | 93,486 | 179,004 | 93,486 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 96,885 | 11,439 | 96,885 | 11,439 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,029 | 178,583 | 8,250.91 | 5,580.72 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,396 | 94,950 | 22,549.50 | 11,868.75 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,914 | 393,174 | 14,966.06 | 12,286.69 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 340,140 | 254,400 | 340,140 | 254,400 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 178,227 | 92,559 | 178,227 | 92,559 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 253,440 | 167,772 | 7,920 | 5,242.88 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 180,077 | 94,409 | 180,077 | 94,409 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 178,455 | 92,787 | 178,455 | 92,787 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 178,109 | 92,441 | 178,109 | 92,441 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 211,046 | 125,378 | 4,138.16 | 2,458.39 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 240,934 | 155,266 | 2,409.34 | 1,552.66 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 211,039 | 125,371 | 4,138.02 | 2,458.25 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 240,927 | 155,259 | 2,409.27 | 1,552.59 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 211,068 | 125,400 | 4,138.59 | 2,458.82 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 240,956 | 155,288 | 2,409.56 | 1,552.88 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 178,885 | 93,217 | 178,885 | 93,217 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 198,665 | 112,997 | 6,208.28 | 3,531.16 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 239,267 | 153,599 | 2,392.67 | 1,535.99 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 198,216 | 112,548 | 6,194.25 | 3,517.12 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 186,682 | 100,906 | 5,833.81 | 3,153.31 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 179,713 | 94,045 | 179,713 | 94,045 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 179,548 | 93,871 | 179,548 | 93,871 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 238,921 | 153,253 | 2,389.21 | 1,532.53 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 198,084 | 112,416 | 6,190.12 | 3,513 |
| append-log | stable | 100 | len | 1 / call | 1 | 178,118 | 92,450 | 178,118 | 92,450 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 178,227 | 92,559 | 178,227 | 92,559 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 796,657 | 711,037 | 7,966.57 | 7,110.37 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 379,030 | 293,290 | 3,790.30 | 2,932.90 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 349,022 | 263,282 | 10,906.94 | 8,227.56 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 176,676 | 90,936 | 176,676 | 90,936 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,766 | 254,026 | 339,766 | 254,026 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 177,828 | 92,160 | 177,828 | 92,160 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,335 | 100,559 | 5,822.97 | 3,142.47 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 182,841 | 97,059 | 22,855.12 | 12,132.38 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 640,069 | 554,329 | 20,002.16 | 17,322.78 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 509,409 | 423,669 | 509,409 | 423,669 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 178,227 | 92,559 | 178,227 | 92,559 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 345,992 | 260,324 | 10,812.25 | 8,135.12 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 180,351 | 94,683 | 180,351 | 94,683 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 178,455 | 92,787 | 178,455 | 92,787 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 178,229 | 92,561 | 178,229 | 92,561 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,326,716 | 3,241,048 | 665.21 | 648.08 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,392,604 | 6,306,936 | 639.26 | 630.69 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,326,709 | 3,241,041 | 665.21 | 648.08 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,392,597 | 6,306,929 | 639.26 | 630.69 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,326,738 | 3,241,070 | 665.21 | 648.08 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,392,626 | 6,306,958 | 639.26 | 630.70 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 178,885 | 93,217 | 178,885 | 93,217 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 278,939 | 193,271 | 8,716.84 | 6,039.72 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,301,837 | 6,216,169 | 630.18 | 621.62 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 198,216 | 112,548 | 6,194.25 | 3,517.12 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 268,487 | 182,705 | 8,390.22 | 5,709.53 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 179,987 | 94,319 | 179,987 | 94,319 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 179,822 | 94,145 | 179,822 | 94,145 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,192,591 | 6,106,923 | 619.26 | 610.69 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 278,358 | 192,690 | 8,698.69 | 6,021.56 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 178,238 | 92,570 | 178,238 | 92,570 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 178,227 | 92,559 | 178,227 | 92,559 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,842,280 | 51,130,002 | 5,284.23 | 5,113.00 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 432,206 | 346,466 | 1,688.30 | 1,353.38 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 351,503 | 265,763 | 10,984.47 | 8,305.09 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 176,676 | 90,936 | 176,676 | 90,936 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,766 | 254,026 | 339,766 | 254,026 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 177,828 | 92,160 | 177,828 | 92,160 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 268,140 | 182,358 | 8,379.38 | 5,698.69 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 182,727 | 97,059 | 22,840.88 | 12,132.38 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,381 | 554,641 | 20,011.91 | 17,332.53 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 420,140 | 334,400 | 420,140 | 334,400 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 178,227 | 92,559 | 178,227 | 92,559 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 914,212 | 828,544 | 28,569.12 | 25,892 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 260,625 | 174,957 | 260,625 | 174,957 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 178,455 | 92,787 | 178,455 | 92,787 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 178,229 | 92,561 | 178,229 | 92,561 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,406,026 | 31,320,358 | 628.11 | 626.39 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,630,894 | 62,545,226 | 626.31 | 625.45 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,406,019 | 31,320,351 | 628.11 | 626.39 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,630,887 | 62,545,219 | 626.31 | 625.45 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,406,048 | 31,320,380 | 628.11 | 626.40 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,630,916 | 62,545,248 | 626.31 | 625.45 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 178,885 | 93,217 | 178,885 | 93,217 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 279,213 | 193,545 | 8,725.41 | 6,048.28 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,730,127 | 61,644,459 | 617.30 | 616.44 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 198,216 | 112,548 | 6,194.25 | 3,517.12 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 266,853 | 181,071 | 8,339.16 | 5,658.47 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 260,261 | 174,593 | 260,261 | 174,593 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 260,096 | 174,419 | 260,096 | 174,419 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,630,881 | 60,545,213 | 606.31 | 605.45 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 278,632 | 192,964 | 8,707.25 | 6,030.12 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 178,238 | 92,570 | 178,238 | 92,570 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 178,227 | 92,559 | 178,227 | 92,559 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 566,541,570 | 549,761,580 | 5,665.42 | 5,497.62 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 514,878 | 429,138 | 2,011.24 | 1,676.32 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,837 | 346,097 | 13,494.91 | 10,815.53 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 176,676 | 90,936 | 176,676 | 90,936 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,766 | 254,026 | 339,766 | 254,026 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 177,828 | 92,160 | 177,828 | 92,160 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 266,506 | 180,724 | 8,328.31 | 5,647.62 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 182,727 | 97,059 | 22,840.88 | 12,132.38 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 183,227 | 97,822 | 183,227 | 97,822 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 392,608 | 306,938 | 24.54 | 19.18 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 94,046 | 9,004 | 94,046 | 9,004 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 96,970 | 11,599 | 96,970 | 11,599 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 122,592 | 36,730 | 1,225.92 | 367.30 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 110,688 | 24,826 | 1,106.88 | 248.26 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 106,430 | 20,692 | 1,662.97 | 323.31 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 98,523 | 13,152 | 98,523 | 13,152 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 107,158 | 21,420 | 2,143.16 | 428.40 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 97,341 | 11,970 | 97,341 | 11,970 |
| blob | retained | 100 | finish | 1 / call | 1 | 175,470 | 90,428 | 175,470 | 90,428 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 94,010 | 8,968 | 94,010 | 8,968 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 97,245 | 11,874 | 97,245 | 11,874 |
| blob | retained | 100 | len | 1 / call | 1 | 97,253 | 11,882 | 97,253 | 11,882 |
| blob | retained | 100 | populate | 100 / byte | 1 | 382,468 | 296,953 | 3,824.68 | 2,969.53 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 105,941 | 20,203 | 6,621.31 | 1,262.69 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 97,652 | 12,281 | 97,652 | 12,281 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 106,381 | 20,643 | 1,662.20 | 322.55 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 106,837 | 21,099 | 1,068.37 | 210.99 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 106,319 | 20,581 | 2,126.38 | 411.62 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 98,321 | 12,950 | 98,321 | 12,950 |
| blob | retained | 100 | stats | 1 / call | 1 | 97,178 | 11,807 | 97,178 | 11,807 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 343,706 | 258,053 | 343,706 | 258,053 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 392,591 | 306,938 | 24.54 | 19.18 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 94,542 | 9,246 | 94,542 | 9,246 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 97,466 | 11,841 | 97,466 | 11,841 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 301,546 | 215,684 | 30.15 | 21.57 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 300,948 | 215,086 | 30.09 | 21.51 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 106,430 | 20,692 | 1,662.97 | 323.31 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 98,523 | 13,152 | 98,523 | 13,152 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 107,919 | 22,181 | 843.12 | 173.29 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 97,341 | 11,970 | 97,341 | 11,970 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 175,966 | 90,670 | 175,966 | 90,670 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 94,010 | 8,968 | 94,010 | 8,968 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 97,245 | 11,874 | 97,245 | 11,874 |
| blob | retained | 10,000 | len | 1 / call | 1 | 97,253 | 11,882 | 97,253 | 11,882 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 392,502 | 306,722 | 39.25 | 30.67 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 185,941 | 100,203 | 11,621.31 | 6,262.69 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 97,652 | 12,281 | 97,652 | 12,281 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 106,381 | 20,643 | 1,662.20 | 322.55 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 300,459 | 214,603 | 30.05 | 21.46 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 107,117 | 21,379 | 836.85 | 167.02 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 98,312 | 12,941 | 98,312 | 12,941 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 97,178 | 11,807 | 97,178 | 11,807 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,742 | 258,073 | 343,742 | 258,073 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 392,627 | 306,958 | 24.54 | 19.18 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 94,542 | 9,246 | 94,542 | 9,246 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 97,466 | 11,841 | 97,466 | 11,841 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,343,725 | 1,257,733 | 13.44 | 12.58 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,500,493 | 1,414,501 | 15.00 | 14.15 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 107,170 | 21,178 | 1,674.53 | 330.91 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 99,015 | 13,390 | 99,015 | 13,390 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 188,448 | 102,456 | 1,472.25 | 800.44 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 97,828 | 12,203 | 97,828 | 12,203 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,966 | 90,670 | 175,966 | 90,670 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 94,506 | 9,210 | 94,506 | 9,210 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 97,719 | 12,094 | 97,719 | 12,094 |
| blob | retained | 100,000 | len | 1 / call | 1 | 97,727 | 12,102 | 97,727 | 12,102 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,198,147 | 2,597,725 | 31.98 | 25.98 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 194,973 | 108,981 | 1,523.23 | 851.41 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 98,140 | 12,515 | 98,140 | 12,515 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 107,121 | 21,129 | 1,673.77 | 330.14 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,791,836 | 1,705,844 | 17.92 | 17.06 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 187,871 | 101,879 | 1,467.74 | 795.93 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 98,821 | 13,196 | 98,821 | 13,196 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 97,652 | 12,027 | 97,652 | 12,027 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,814 | 258,073 | 343,814 | 258,073 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,892 | 466,000 | 34.49 | 29.12 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 175,214 | 89,836 | 175,214 | 89,836 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 178,138 | 92,431 | 178,138 | 92,431 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 202,968 | 116,884 | 2,029.68 | 1,168.84 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 191,064 | 104,980 | 1,910.64 | 1,049.80 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 186,806 | 100,846 | 2,918.84 | 1,575.72 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 179,466 | 93,873 | 179,466 | 93,873 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 187,534 | 101,574 | 3,750.68 | 2,031.48 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 178,284 | 92,691 | 178,284 | 92,691 |
| blob | stable | 100 | finish | 1 / call | 1 | 256,638 | 171,260 | 256,638 | 171,260 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 174,953 | 89,689 | 174,953 | 89,689 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 178,188 | 92,595 | 178,188 | 92,595 |
| blob | stable | 100 | len | 1 / call | 1 | 178,196 | 92,603 | 178,196 | 92,603 |
| blob | stable | 100 | populate | 100 / byte | 1 | 376,206 | 290,227 | 3,762.06 | 2,902.27 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 186,317 | 100,357 | 11,644.81 | 6,272.31 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 178,595 | 93,002 | 178,595 | 93,002 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 186,757 | 100,797 | 2,918.08 | 1,574.95 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 187,213 | 101,253 | 1,872.13 | 1,012.53 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 186,695 | 100,735 | 3,733.90 | 2,014.70 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 179,264 | 93,671 | 179,264 | 93,671 |
| blob | stable | 100 | stats | 1 / call | 1 | 178,121 | 92,528 | 178,121 | 92,528 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 344,068 | 258,193 | 344,068 | 258,193 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 551,875 | 466,000 | 34.49 | 29.12 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 175,485 | 89,967 | 175,485 | 89,967 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 178,409 | 92,562 | 178,409 | 92,562 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 301,922 | 215,838 | 30.19 | 21.58 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 300,838 | 214,754 | 30.08 | 21.48 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 186,806 | 100,846 | 2,918.84 | 1,575.72 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 179,466 | 93,873 | 179,466 | 93,873 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 188,295 | 102,335 | 1,471.05 | 799.49 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 178,284 | 92,691 | 178,284 | 92,691 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 256,909 | 171,391 | 256,909 | 171,391 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 174,953 | 89,689 | 174,953 | 89,689 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 178,188 | 92,595 | 178,188 | 92,595 |
| blob | stable | 10,000 | len | 1 / call | 1 | 178,196 | 92,603 | 178,196 | 92,603 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 386,226 | 300,110 | 38.62 | 30.01 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 186,317 | 100,357 | 11,644.81 | 6,272.31 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 178,595 | 93,002 | 178,595 | 93,002 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 186,757 | 100,797 | 2,918.08 | 1,574.95 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 300,835 | 214,757 | 30.08 | 21.48 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 187,493 | 101,533 | 1,464.79 | 793.23 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 179,255 | 93,662 | 179,255 | 93,662 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 178,121 | 92,528 | 178,121 | 92,528 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 424,104 | 338,213 | 424,104 | 338,213 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 715,063 | 629,172 | 44.69 | 39.32 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 175,485 | 89,967 | 175,485 | 89,967 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 178,409 | 92,562 | 178,409 | 92,562 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,421,671 | 1,335,457 | 14.22 | 13.35 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,572,607 | 1,486,393 | 15.73 | 14.86 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 187,546 | 101,332 | 2,930.41 | 1,583.31 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 179,958 | 94,111 | 179,958 | 94,111 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 268,824 | 182,610 | 2,100.19 | 1,426.64 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 178,767 | 92,911 | 178,767 | 92,911 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 256,909 | 171,391 | 256,909 | 171,391 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 175,445 | 89,918 | 175,445 | 89,918 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 178,658 | 92,802 | 178,658 | 92,802 |
| blob | stable | 100,000 | len | 1 / call | 1 | 178,666 | 92,810 | 178,666 | 92,810 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,975,951 | 3,373,633 | 39.76 | 33.74 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 194,944 | 108,730 | 1,523 | 849.45 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 179,083 | 93,236 | 179,083 | 93,236 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 187,497 | 101,283 | 2,929.64 | 1,582.55 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,869,782 | 1,783,568 | 18.70 | 17.84 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 268,247 | 182,033 | 2,095.68 | 1,422.13 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 179,760 | 93,904 | 179,760 | 93,904 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 178,591 | 92,735 | 178,591 | 92,735 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,892 | 99,079 | 1,848.92 | 990.79 |
| cell | retained | 100 | get | 100 / byte | 1 | 101,911 | 16,091 | 1,019.11 | 160.91 |
| cell | retained | 100 | populate | 1 / set | 1 | 187,159 | 101,638 | 187,159 | 101,638 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 204,142 | 118,339 | 204,142 | 118,339 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 185,219 | 99,416 | 185,219 | 99,416 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 183,729 | 98,279 | 183,729 | 98,279 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 200,483 | 114,680 | 200,483 | 114,680 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 181,435 | 95,645 | 181,435 | 95,645 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 182,065 | 96,252 | 182,065 | 96,252 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 475,204 | 389,391 | 47.52 | 38.94 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 280,545 | 194,725 | 28.05 | 19.47 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 374,205 | 288,684 | 374,205 | 288,684 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 474,402 | 388,324 | 474,402 | 388,324 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 473,478 | 387,400 | 473,478 | 387,400 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 183,729 | 98,279 | 183,729 | 98,279 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 371,750 | 285,672 | 371,750 | 285,672 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 370,826 | 284,748 | 370,826 | 284,748 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 196,558 | 110,480 | 196,558 | 110,480 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,307,704 | 2,221,891 | 23.08 | 22.22 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,420,545 | 1,334,725 | 14.21 | 13.35 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,223,435 | 1,137,914 | 1,223,435 | 1,137,914 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,604,402 | 2,518,324 | 2,604,402 | 2,518,324 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,603,478 | 2,517,400 | 2,603,478 | 2,517,400 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 343,729 | 258,279 | 343,729 | 258,279 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,281,750 | 1,195,672 | 1,281,750 | 1,195,672 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,826 | 1,194,748 | 1,280,826 | 1,194,748 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 971,558 | 885,480 | 971,558 | 885,480 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 347,020 | 260,884 | 3,470.20 | 2,608.84 |
| cell | stable | 100 | get | 100 / byte | 1 | 184,357 | 98,214 | 1,843.57 | 982.14 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,925 | 263,068 | 348,925 | 263,068 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 366,869 | 280,850 | 366,869 | 280,850 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,576 | 261,437 | 347,576 | 261,437 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 346,401 | 260,729 | 346,401 | 260,729 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 361,553 | 275,528 | 361,553 | 275,528 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 342,123 | 256,111 | 342,123 | 256,111 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,753 | 256,718 | 342,753 | 256,718 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 657,186 | 571,023 | 65.72 | 57.10 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 382,620 | 296,450 | 38.26 | 29.64 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 533,897 | 448,040 | 533,897 | 448,040 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 816,340 | 730,072 | 816,340 | 730,072 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 815,416 | 729,148 | 815,416 | 729,148 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 344,103 | 258,431 | 344,103 | 258,431 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 532,663 | 446,249 | 532,663 | 446,249 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 531,739 | 445,325 | 531,739 | 445,325 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 357,471 | 271,057 | 357,471 | 271,057 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,909,686 | 2,823,523 | 29.10 | 28.24 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,022,620 | 1,936,450 | 20.23 | 19.36 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,381,135 | 1,295,278 | 1,381,135 | 1,295,278 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,046,340 | 2,960,072 | 3,046,340 | 2,960,072 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,045,416 | 2,959,148 | 3,045,416 | 2,959,148 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 504,103 | 418,431 | 504,103 | 418,431 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,362,663 | 1,276,249 | 1,362,663 | 1,276,249 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,361,739 | 1,275,325 | 1,361,739 | 1,275,325 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 1,052,471 | 966,057 | 1,052,471 | 966,057 |
| deque | retained | 100 | back | 1 / entry | 1 | 98,566 | 13,120 | 98,566 | 13,120 |
| deque | retained | 100 | front | 1 / entry | 1 | 98,540 | 13,094 | 98,540 | 13,094 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 172,751 | 87,305 | 5,398.47 | 2,728.28 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 99,186 | 13,740 | 99,186 | 13,740 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 97,475 | 12,029 | 97,475 | 12,029 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 97,141 | 11,695 | 97,141 | 11,695 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 125,181 | 39,735 | 2,454.53 | 779.12 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 150,110 | 64,664 | 1,501.10 | 646.64 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 125,174 | 39,728 | 2,454.39 | 778.98 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 150,103 | 64,657 | 1,501.03 | 646.57 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 125,203 | 39,757 | 2,454.96 | 779.55 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 150,132 | 64,686 | 1,501.32 | 646.86 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 98,099 | 12,653 | 98,099 | 12,653 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 114,759 | 29,313 | 3,586.22 | 916.03 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 148,475 | 63,029 | 1,484.75 | 630.29 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 114,252 | 28,806 | 3,570.38 | 900.19 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 104,231 | 18,785 | 3,257.22 | 587.03 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 98,992 | 13,546 | 98,992 | 13,546 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 98,707 | 13,261 | 98,707 | 13,261 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 148,097 | 62,651 | 1,480.97 | 626.51 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 114,160 | 28,714 | 3,567.50 | 897.31 |
| deque | retained | 100 | len | 1 / call | 1 | 97,148 | 11,702 | 97,148 | 11,702 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 315,012 | 229,541 | 9,844.12 | 7,173.16 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,853 | 93,382 | 178,853 | 93,382 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 324,106 | 238,635 | 10,128.31 | 7,457.34 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 179,274 | 93,803 | 179,274 | 93,803 |
| deque | retained | 100 | populate | 100 / entry | 1 | 642,104 | 556,888 | 6,421.04 | 5,568.88 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 318,237 | 232,766 | 9,944.91 | 7,273.94 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 178,534 | 93,063 | 178,534 | 93,063 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 332,623 | 247,152 | 10,394.47 | 7,723.50 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,995 | 93,524 | 178,995 | 93,524 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 98,479 | 13,033 | 98,479 | 13,033 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 104,424 | 18,978 | 3,263.25 | 593.06 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,988 | 15,542 | 12,623.50 | 1,942.75 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 222,574 | 137,103 | 2,225.74 | 1,371.03 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 189,153 | 103,682 | 5,911.03 | 3,240.06 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,831 | 93,360 | 178,831 | 93,360 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 178,686 | 93,240 | 178,686 | 93,240 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 98,660 | 13,214 | 98,660 | 13,214 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 348,867 | 263,421 | 10,902.09 | 8,231.91 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 179,548 | 94,102 | 179,548 | 94,102 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 97,475 | 12,029 | 97,475 | 12,029 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 97,261 | 11,815 | 97,261 | 11,815 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,744,553 | 2,659,107 | 548.80 | 531.72 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,389,272 | 5,303,826 | 538.93 | 530.38 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,744,546 | 2,659,100 | 548.80 | 531.71 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,389,265 | 5,303,819 | 538.93 | 530.38 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,744,575 | 2,659,129 | 548.81 | 531.72 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,389,294 | 5,303,848 | 538.93 | 530.38 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 98,099 | 12,653 | 98,099 | 12,653 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 195,121 | 109,675 | 6,097.53 | 3,427.34 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,298,537 | 5,213,091 | 529.85 | 521.31 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 114,252 | 28,806 | 3,570.38 | 900.19 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 184,506 | 99,060 | 5,765.81 | 3,095.62 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 179,354 | 93,908 | 179,354 | 93,908 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 179,069 | 93,623 | 179,069 | 93,623 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,189,259 | 5,103,813 | 518.93 | 510.38 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 194,522 | 109,076 | 6,078.81 | 3,408.62 |
| deque | retained | 10,000 | len | 1 / call | 1 | 97,268 | 11,822 | 97,268 | 11,822 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 476,855 | 391,384 | 14,901.72 | 12,230.75 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,973 | 173,502 | 258,973 | 173,502 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 327,298 | 241,827 | 10,228.06 | 7,557.09 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 179,274 | 93,803 | 179,274 | 93,803 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,275,322 | 49,568,672 | 5,127.53 | 4,956.87 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 478,643 | 393,172 | 14,957.59 | 12,286.62 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 349,001 | 263,530 | 349,001 | 263,530 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 493,029 | 407,558 | 15,407.16 | 12,736.19 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,995 | 93,524 | 178,995 | 93,524 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 98,479 | 13,033 | 98,479 | 13,033 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 184,699 | 99,253 | 5,771.84 | 3,101.66 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 180,988 | 95,542 | 22,623.50 | 11,942.75 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 281,531 | 196,060 | 1,099.73 | 765.86 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 192,134 | 106,663 | 6,004.19 | 3,333.22 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,831 | 93,360 | 178,831 | 93,360 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 178,686 | 93,240 | 178,686 | 93,240 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 98,660 | 13,214 | 98,660 | 13,214 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,399,727 | 1,314,281 | 43,741.47 | 41,071.28 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 259,910 | 174,464 | 259,910 | 174,464 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 97,475 | 12,029 | 97,475 | 12,029 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 97,261 | 11,815 | 97,261 | 11,815 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,312,679 | 26,227,233 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,605,106 | 52,519,660 | 526.05 | 525.20 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,312,672 | 26,227,226 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,605,099 | 52,519,653 | 526.05 | 525.20 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,312,701 | 26,227,255 | 526.24 | 524.53 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,605,128 | 52,519,682 | 526.05 | 525.20 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 98,099 | 12,653 | 98,099 | 12,653 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 275,483 | 190,037 | 8,608.84 | 5,938.66 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,704,371 | 51,618,925 | 517.04 | 516.19 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 114,252 | 28,806 | 3,570.38 | 900.19 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,428 | 178,982 | 8,263.38 | 5,593.19 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 259,716 | 174,270 | 259,716 | 174,270 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 259,431 | 173,985 | 259,431 | 173,985 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,605,093 | 50,519,647 | 506.05 | 505.20 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 274,884 | 189,438 | 8,590.12 | 5,919.94 |
| deque | retained | 100,000 | len | 1 / call | 1 | 97,268 | 11,822 | 97,268 | 11,822 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 637,277 | 551,806 | 19,914.91 | 17,243.94 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,973 | 173,502 | 258,973 | 173,502 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 407,720 | 322,249 | 12,741.25 | 10,070.28 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 179,274 | 93,803 | 179,274 | 93,803 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 542,917,535 | 526,191,397 | 5,429.18 | 5,261.91 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 639,043 | 553,572 | 19,970.09 | 17,299.12 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 338,534 | 253,063 | 338,534 | 253,063 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 573,429 | 487,958 | 17,919.66 | 15,248.69 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,995 | 93,524 | 178,995 | 93,524 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 98,479 | 13,033 | 98,479 | 13,033 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,621 | 179,175 | 8,269.41 | 5,599.22 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,988 | 95,542 | 22,623.50 | 11,942.75 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 364,907 | 279,436 | 1,425.42 | 1,091.55 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 272,556 | 187,085 | 8,517.38 | 5,846.41 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,831 | 93,360 | 178,831 | 93,360 |
| deque | stable | 100 | back | 1 / entry | 1 | 179,525 | 93,857 | 179,525 | 93,857 |
| deque | stable | 100 | front | 1 / entry | 1 | 179,499 | 93,831 | 179,499 | 93,831 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,490 | 166,822 | 7,890.31 | 5,213.19 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 180,057 | 94,389 | 180,057 | 94,389 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 178,418 | 92,750 | 178,418 | 92,750 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 178,084 | 92,416 | 178,084 | 92,416 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 211,164 | 125,496 | 4,140.47 | 2,460.71 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 241,101 | 155,433 | 2,411.01 | 1,554.33 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 211,157 | 125,489 | 4,140.33 | 2,460.57 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 241,094 | 155,426 | 2,410.94 | 1,554.26 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 211,186 | 125,518 | 4,140.90 | 2,461.14 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 241,123 | 155,455 | 2,411.23 | 1,554.55 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 178,954 | 93,286 | 178,954 | 93,286 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 198,766 | 113,098 | 6,211.44 | 3,534.31 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 239,466 | 153,798 | 2,394.66 | 1,537.98 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 198,347 | 112,679 | 6,198.34 | 3,521.22 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 186,733 | 100,957 | 5,835.41 | 3,154.91 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 179,759 | 94,091 | 179,759 | 94,091 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 179,594 | 93,917 | 179,594 | 93,917 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 239,088 | 153,420 | 2,390.88 | 1,534.20 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 198,167 | 112,499 | 6,192.72 | 3,515.59 |
| deque | stable | 100 | len | 1 / call | 1 | 178,091 | 92,423 | 178,091 | 92,423 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 475,438 | 389,745 | 14,857.44 | 12,179.53 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,812 | 174,119 | 259,812 | 174,119 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 481,649 | 395,956 | 15,051.53 | 12,373.62 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 340,140 | 254,447 | 340,140 | 254,447 |
| deque | stable | 100 | populate | 100 / entry | 1 | 777,136 | 691,698 | 7,771.36 | 6,916.98 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 472,278 | 386,585 | 14,758.69 | 12,080.78 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 339,296 | 253,603 | 339,296 | 253,603 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,781 | 398,088 | 15,118.16 | 12,440.25 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,664 | 253,971 | 339,664 | 253,971 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 179,334 | 93,666 | 179,334 | 93,666 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,926 | 101,150 | 5,841.44 | 3,160.94 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 183,433 | 97,651 | 22,929.12 | 12,206.38 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 379,217 | 293,524 | 3,792.17 | 2,935.24 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,979 | 263,286 | 10,905.59 | 8,227.69 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,593 | 253,900 | 339,593 | 253,900 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 179,645 | 93,977 | 179,645 | 93,977 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 179,619 | 93,951 | 179,619 | 93,951 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 345,042 | 259,374 | 10,782.56 | 8,105.44 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 180,331 | 94,663 | 180,331 | 94,663 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 178,418 | 92,750 | 178,418 | 92,750 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 178,204 | 92,536 | 178,204 | 92,536 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,331,784 | 3,246,116 | 666.22 | 649.09 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,402,671 | 6,317,003 | 640.27 | 631.70 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,331,777 | 3,246,109 | 666.22 | 649.09 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,402,664 | 6,316,996 | 640.27 | 631.70 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,331,806 | 3,246,138 | 666.23 | 649.10 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,402,693 | 6,317,025 | 640.27 | 631.70 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 178,954 | 93,286 | 178,954 | 93,286 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 279,040 | 193,372 | 8,720 | 6,042.88 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,311,936 | 6,226,268 | 631.19 | 622.63 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 198,347 | 112,679 | 6,198.34 | 3,521.22 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 268,538 | 182,756 | 8,391.81 | 5,711.12 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 180,033 | 94,365 | 180,033 | 94,365 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 179,868 | 94,191 | 179,868 | 94,191 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,202,658 | 6,116,990 | 620.27 | 611.70 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 278,441 | 192,773 | 8,701.28 | 6,024.16 |
| deque | stable | 10,000 | len | 1 / call | 1 | 178,211 | 92,543 | 178,211 | 92,543 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 637,105 | 551,412 | 19,909.53 | 17,231.62 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,932 | 174,239 | 259,932 | 174,239 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 484,341 | 398,648 | 15,135.66 | 12,457.75 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 340,140 | 254,447 | 340,140 | 254,447 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,377,249 | 49,666,159 | 5,137.72 | 4,966.62 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 632,596 | 546,903 | 19,768.62 | 17,090.72 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 508,565 | 422,872 | 508,565 | 422,872 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 644,099 | 558,406 | 20,128.09 | 17,450.19 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,664 | 253,971 | 339,664 | 253,971 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 179,334 | 93,666 | 179,334 | 93,666 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 268,731 | 182,949 | 8,397.84 | 5,717.16 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 183,319 | 97,651 | 22,914.88 | 12,206.38 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 433,073 | 347,380 | 1,691.69 | 1,356.95 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 351,460 | 265,767 | 10,983.12 | 8,305.22 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,593 | 253,900 | 339,593 | 253,900 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 179,645 | 93,977 | 179,645 | 93,977 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 179,619 | 93,951 | 179,619 | 93,951 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 913,262 | 827,594 | 28,539.44 | 25,862.31 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 260,605 | 174,937 | 260,605 | 174,937 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 178,418 | 92,750 | 178,418 | 92,750 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 178,204 | 92,536 | 178,204 | 92,536 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,456,094 | 31,370,426 | 629.11 | 627.40 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,730,961 | 62,645,293 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,456,087 | 31,370,419 | 629.11 | 627.40 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,730,954 | 62,645,286 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,456,116 | 31,370,448 | 629.11 | 627.40 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,730,983 | 62,645,315 | 627.31 | 626.45 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 178,954 | 93,286 | 178,954 | 93,286 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 279,314 | 193,646 | 8,728.56 | 6,051.44 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,830,226 | 61,744,558 | 618.30 | 617.45 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 198,347 | 112,679 | 6,198.34 | 3,521.22 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 266,905 | 181,123 | 8,340.78 | 5,660.09 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 260,307 | 174,639 | 260,307 | 174,639 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 260,142 | 174,465 | 260,142 | 174,465 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,730,948 | 60,645,280 | 607.31 | 606.45 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 278,715 | 193,047 | 8,709.84 | 6,032.72 |
| deque | stable | 100,000 | len | 1 / call | 1 | 178,211 | 92,543 | 178,211 | 92,543 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 717,439 | 631,746 | 22,419.97 | 19,742.06 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,932 | 174,239 | 259,932 | 174,239 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,675 | 478,982 | 17,646.09 | 14,968.19 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 340,140 | 254,447 | 340,140 | 254,447 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 551,973,483 | 535,203,833 | 5,519.73 | 5,352.04 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,908 | 547,215 | 19,778.38 | 17,100.47 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 419,296 | 333,603 | 419,296 | 333,603 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 644,411 | 558,718 | 20,137.84 | 17,459.94 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,664 | 253,971 | 339,664 | 253,971 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 179,334 | 93,666 | 179,334 | 93,666 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 267,098 | 181,316 | 8,346.81 | 5,666.12 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 183,319 | 97,651 | 22,914.88 | 12,206.38 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 515,745 | 430,052 | 2,014.63 | 1,679.89 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,794 | 346,101 | 13,493.56 | 10,815.66 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,593 | 253,900 | 339,593 | 253,900 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 97,193 | 11,747 | 97,193 | 11,747 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 173,059 | 87,613 | 5,408.09 | 2,737.91 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 99,184 | 13,738 | 99,184 | 13,738 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 97,480 | 12,034 | 97,480 | 12,034 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 97,141 | 11,695 | 97,141 | 11,695 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 125,162 | 39,716 | 2,454.16 | 778.75 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 150,042 | 64,596 | 1,500.42 | 645.96 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 125,155 | 39,709 | 2,454.02 | 778.61 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 150,035 | 64,589 | 1,500.35 | 645.89 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 125,177 | 39,731 | 2,454.45 | 779.04 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 150,057 | 64,611 | 1,500.57 | 646.11 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 98,122 | 12,676 | 98,122 | 12,676 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 114,750 | 29,304 | 3,585.94 | 915.75 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 148,239 | 62,793 | 1,482.39 | 627.93 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 114,084 | 28,638 | 3,565.12 | 894.94 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 104,260 | 18,814 | 3,258.12 | 587.94 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 99,023 | 13,577 | 99,023 | 13,577 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 98,738 | 13,292 | 98,738 | 13,292 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 148,022 | 62,576 | 1,480.22 | 625.76 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 114,169 | 28,723 | 3,567.78 | 897.59 |
| history-ring | retained | 100 | len | 1 / call | 1 | 97,148 | 11,702 | 97,148 | 11,702 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 97,260 | 11,814 | 97,260 | 11,814 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 97,269 | 11,823 | 97,269 | 11,823 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 590,086 | 504,686 | 5,900.86 | 5,046.86 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 326,241 | 240,713 | 10,195.03 | 7,522.28 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 179,090 | 93,562 | 179,090 | 93,562 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 98,491 | 13,045 | 98,491 | 13,045 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 104,434 | 18,988 | 3,263.56 | 593.38 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 100,997 | 15,551 | 12,624.62 | 1,943.88 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 97,313 | 11,867 | 97,313 | 11,867 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 349,175 | 263,729 | 10,911.72 | 8,241.53 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 179,546 | 94,100 | 179,546 | 94,100 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 97,480 | 12,034 | 97,480 | 12,034 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 97,261 | 11,815 | 97,261 | 11,815 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,739,584 | 2,654,138 | 547.81 | 530.72 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,379,304 | 5,293,858 | 537.93 | 529.39 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,739,577 | 2,654,131 | 547.81 | 530.72 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,379,297 | 5,293,851 | 537.93 | 529.39 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,739,599 | 2,654,153 | 547.81 | 530.72 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,379,319 | 5,293,873 | 537.93 | 529.39 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 98,122 | 12,676 | 98,122 | 12,676 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 195,112 | 109,666 | 6,097.25 | 3,427.06 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,288,401 | 5,202,955 | 528.84 | 520.30 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 114,084 | 28,638 | 3,565.12 | 894.94 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 184,535 | 99,089 | 5,766.72 | 3,096.53 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 179,385 | 93,939 | 179,385 | 93,939 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 179,100 | 93,654 | 179,100 | 93,654 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,179,284 | 5,093,838 | 517.93 | 509.38 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 194,531 | 109,085 | 6,079.09 | 3,408.91 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 97,268 | 11,822 | 97,268 | 11,822 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 97,260 | 11,814 | 97,260 | 11,814 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 97,269 | 11,823 | 97,269 | 11,823 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,574,760 | 43,866,882 | 4,557.48 | 4,386.69 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 490,509 | 404,981 | 15,328.41 | 12,655.66 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 349,108 | 263,580 | 349,108 | 263,580 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 98,491 | 13,045 | 98,491 | 13,045 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 184,709 | 99,263 | 5,772.16 | 3,101.97 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 180,997 | 95,551 | 22,624.62 | 11,943.88 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 97,313 | 11,867 | 97,313 | 11,867 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,400,035 | 1,314,589 | 43,751.09 | 41,080.91 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 259,908 | 174,462 | 259,908 | 174,462 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 97,480 | 12,034 | 97,480 | 12,034 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 97,261 | 11,815 | 97,261 | 11,815 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,262,710 | 26,177,264 | 525.24 | 523.53 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,505,138 | 52,419,692 | 525.05 | 524.20 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,262,703 | 26,177,257 | 525.24 | 523.53 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,505,131 | 52,419,685 | 525.05 | 524.20 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,262,725 | 26,177,279 | 525.24 | 523.54 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,505,153 | 52,419,707 | 525.05 | 524.20 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 98,122 | 12,676 | 98,122 | 12,676 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 275,474 | 190,028 | 8,608.56 | 5,938.38 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,604,235 | 51,518,789 | 516.04 | 515.19 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 114,084 | 28,638 | 3,565.12 | 894.94 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,456 | 179,010 | 8,264.25 | 5,594.06 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 259,747 | 174,301 | 259,747 | 174,301 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 259,462 | 174,016 | 259,462 | 174,016 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,505,118 | 50,419,672 | 505.05 | 504.20 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 274,893 | 189,447 | 8,590.41 | 5,920.22 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 97,268 | 11,822 | 97,268 | 11,822 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 97,260 | 11,814 | 97,260 | 11,814 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 97,269 | 11,823 | 97,269 | 11,823 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 485,828,696 | 469,091,826 | 4,858.29 | 4,690.92 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 651,331 | 565,803 | 20,354.09 | 17,681.34 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 339,090 | 253,562 | 339,090 | 253,562 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 98,491 | 13,045 | 98,491 | 13,045 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,630 | 179,184 | 8,269.69 | 5,599.50 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 180,997 | 95,551 | 22,624.62 | 11,943.88 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 178,136 | 92,468 | 178,136 | 92,468 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,798 | 167,130 | 7,899.94 | 5,222.81 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 180,055 | 94,387 | 180,055 | 94,387 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 178,423 | 92,755 | 178,423 | 92,755 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 178,084 | 92,416 | 178,084 | 92,416 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 211,145 | 125,477 | 4,140.10 | 2,460.33 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 241,033 | 155,365 | 2,410.33 | 1,553.65 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 211,138 | 125,470 | 4,139.96 | 2,460.20 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 241,026 | 155,358 | 2,410.26 | 1,553.58 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 211,160 | 125,492 | 4,140.39 | 2,460.63 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 241,048 | 155,380 | 2,410.48 | 1,553.80 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 178,977 | 93,309 | 178,977 | 93,309 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 198,757 | 113,089 | 6,211.16 | 3,534.03 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 239,230 | 153,562 | 2,392.30 | 1,535.62 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 198,179 | 112,511 | 6,193.09 | 3,515.97 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 186,762 | 100,986 | 5,836.31 | 3,155.81 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 179,790 | 94,122 | 179,790 | 94,122 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 179,625 | 93,948 | 179,625 | 93,948 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 239,013 | 153,345 | 2,390.13 | 1,533.45 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 198,176 | 112,508 | 6,193 | 3,515.88 |
| history-ring | stable | 100 | len | 1 / call | 1 | 178,091 | 92,423 | 178,091 | 92,423 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 178,203 | 92,535 | 178,203 | 92,535 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 178,212 | 92,544 | 178,212 | 92,544 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 725,162 | 639,540 | 7,251.62 | 6,395.40 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 476,507 | 390,757 | 14,890.84 | 12,211.16 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,759 | 254,009 | 339,759 | 254,009 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 179,346 | 93,678 | 179,346 | 93,678 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 186,936 | 101,160 | 5,841.75 | 3,161.25 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 183,442 | 97,660 | 22,930.25 | 12,207.50 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 178,256 | 92,588 | 178,256 | 92,588 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 345,350 | 259,682 | 10,792.19 | 8,115.06 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 180,329 | 94,661 | 180,329 | 94,661 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 178,423 | 92,755 | 178,423 | 92,755 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 178,204 | 92,536 | 178,204 | 92,536 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,326,815 | 3,241,147 | 665.23 | 648.10 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,392,703 | 6,307,035 | 639.27 | 630.70 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,326,808 | 3,241,140 | 665.23 | 648.10 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,392,696 | 6,307,028 | 639.27 | 630.70 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,326,830 | 3,241,162 | 665.23 | 648.10 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,392,718 | 6,307,050 | 639.27 | 630.71 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 178,977 | 93,309 | 178,977 | 93,309 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 279,031 | 193,363 | 8,719.72 | 6,042.59 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,301,800 | 6,216,132 | 630.18 | 621.61 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 198,179 | 112,511 | 6,193.09 | 3,515.97 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 268,567 | 182,785 | 8,392.72 | 5,712.03 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 180,064 | 94,396 | 180,064 | 94,396 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 179,899 | 94,222 | 179,899 | 94,222 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,192,683 | 6,107,015 | 619.27 | 610.70 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 278,450 | 192,782 | 8,701.56 | 6,024.44 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 178,211 | 92,543 | 178,211 | 92,543 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 178,203 | 92,535 | 178,203 | 92,535 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 178,212 | 92,544 | 178,212 | 92,544 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,676,735 | 43,964,417 | 4,567.67 | 4,396.44 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 640,143 | 554,393 | 20,004.47 | 17,324.78 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 508,672 | 422,922 | 508,672 | 422,922 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 179,346 | 93,678 | 179,346 | 93,678 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 268,741 | 182,959 | 8,398.16 | 5,717.47 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 183,328 | 97,660 | 22,916 | 12,207.50 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 178,256 | 92,588 | 178,256 | 92,588 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 913,570 | 827,902 | 28,549.06 | 25,871.94 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 260,603 | 174,935 | 260,603 | 174,935 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 178,423 | 92,755 | 178,423 | 92,755 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 178,204 | 92,536 | 178,204 | 92,536 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,406,125 | 31,320,457 | 628.11 | 626.40 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,630,993 | 62,545,325 | 626.31 | 625.45 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,406,118 | 31,320,450 | 628.11 | 626.40 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,630,986 | 62,545,318 | 626.31 | 625.45 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,406,140 | 31,320,472 | 628.11 | 626.40 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,631,008 | 62,545,340 | 626.31 | 625.45 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 178,977 | 93,309 | 178,977 | 93,309 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 279,305 | 193,637 | 8,728.28 | 6,051.16 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,730,090 | 61,644,422 | 617.30 | 616.44 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 198,179 | 112,511 | 6,193.09 | 3,515.97 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 266,933 | 181,151 | 8,341.66 | 5,660.97 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 260,338 | 174,670 | 260,338 | 174,670 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 260,173 | 174,496 | 260,173 | 174,496 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,630,973 | 60,545,305 | 606.31 | 605.45 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 278,724 | 193,056 | 8,710.12 | 6,033 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 178,211 | 92,543 | 178,211 | 92,543 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 178,203 | 92,535 | 178,203 | 92,535 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 178,212 | 92,544 | 178,212 | 92,544 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 494,884,703 | 478,104,321 | 4,948.85 | 4,781.04 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 720,789 | 635,039 | 22,524.66 | 19,844.97 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,759 | 414,009 | 499,759 | 414,009 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 179,346 | 93,678 | 179,346 | 93,678 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 267,107 | 181,325 | 8,347.09 | 5,666.41 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 183,328 | 97,660 | 22,916 | 12,207.50 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 117,802 | 31,989 | 117,802 | 31,989 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 192,320 | 106,507 | 1,923.20 | 1,065.07 |
| map | retained | 100 | any_first | 1 / entries | 1 | 117,831 | 32,018 | 117,831 | 32,018 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 193,241 | 107,428 | 1,932.41 | 1,074.28 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,366,368 | 2,280,594 | 23,663.68 | 22,805.94 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 665,905 | 580,131 | 20,809.53 | 18,129.09 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 143,729 | 57,916 | 5,749.16 | 2,316.64 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 103,531 | 17,718 | 103,531 | 17,718 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 106,582 | 20,769 | 106,582 | 20,769 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,930,104 | 4,842,431 | 49,301.04 | 48,424.31 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,871,420 | 4,785,646 | 48,714.20 | 47,856.46 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 127,862 | 42,049 | 5,114.48 | 1,681.96 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 137,581 | 51,768 | 5,503.24 | 2,070.72 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 212,713 | 126,939 | 212,713 | 126,939 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 115,683 | 29,909 | 115,683 | 29,909 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,605 | 1,278,831 | 42,643.91 | 39,963.47 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,890 | 1,287,116 | 42,902.81 | 40,222.38 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,681,035 | 1,595,261 | 52,532.34 | 49,851.91 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,590,932 | 2,503,259 | 25,909.32 | 25,032.59 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,533,205 | 2,447,431 | 25,332.05 | 24,474.31 |
| map | retained | 100 | find_first | 1 / entries | 1 | 117,821 | 32,008 | 117,821 | 32,008 |
| map | retained | 100 | find_last | 100 / entries | 1 | 192,977 | 107,164 | 1,929.77 | 1,071.64 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 152,890 | 67,077 | 2,997.84 | 1,315.24 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 193,124 | 107,311 | 1,931.24 | 1,073.11 |
| map | retained | 100 | first | 1 / calls | 1 | 118,321 | 32,508 | 118,321 | 32,508 |
| map | retained | 100 | fold | 100 / entries | 1 | 201,148 | 115,335 | 2,011.48 | 1,153.35 |
| map | retained | 100 | for_each | 100 / entries | 1 | 193,308 | 107,495 | 1,933.08 | 1,074.95 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,762,772 | 4,675,112 | 47,627.72 | 46,751.12 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 343,652 | 257,839 | 10,739.12 | 8,057.47 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 103,989 | 18,176 | 103,989 | 18,176 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 103,849 | 18,036 | 103,849 | 18,036 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 106,524 | 20,711 | 106,524 | 20,711 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 106,647 | 20,834 | 106,647 | 20,834 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 208,336 | 122,562 | 208,336 | 122,562 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,876 | 126,102 | 211,876 | 126,102 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 97,983 | 12,537 | 97,983 | 12,537 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 137,748 | 51,935 | 5,509.92 | 2,077.40 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 195,066 | 109,253 | 1,950.66 | 1,092.53 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 137,820 | 52,007 | 4,306.88 | 1,625.22 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 143,609 | 57,796 | 4,487.78 | 1,806.12 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 204,779 | 118,966 | 2,047.79 | 1,189.66 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 147,811 | 61,998 | 4,619.09 | 1,937.44 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 162,313 | 76,500 | 1,623.13 | 765 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 125,923 | 40,110 | 3,935.09 | 1,253.44 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 134,333 | 48,520 | 5,373.32 | 1,940.80 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 128,947 | 43,134 | 5,157.88 | 1,725.36 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 170,218 | 84,405 | 1,702.18 | 844.05 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 134,188 | 48,375 | 4,193.38 | 1,511.72 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 128,891 | 43,078 | 5,155.64 | 1,723.12 |
| map | retained | 100 | last | 1 / calls | 1 | 121,148 | 35,335 | 121,148 | 35,335 |
| map | retained | 100 | len | 1 / calls | 1 | 97,981 | 12,535 | 97,981 | 12,535 |
| map | retained | 100 | new | 1 / calls | 1 | 249,104 | 161,842 | 249,104 | 161,842 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 218,318 | 132,544 | 218,318 | 132,544 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 211,212 | 125,438 | 211,212 | 125,438 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,753,124 | 4,667,678 | 47,531.24 | 46,676.78 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 207,646 | 121,872 | 207,646 | 121,872 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 211,186 | 125,412 | 211,186 | 125,412 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 148,693 | 62,880 | 5,947.72 | 2,515.20 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 142,577 | 56,764 | 5,703.08 | 2,270.56 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 134,604 | 48,791 | 5,384.16 | 1,951.64 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 128,717 | 42,904 | 5,148.68 | 1,716.16 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 147,559 | 61,746 | 5,902.36 | 2,469.84 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 141,618 | 55,805 | 5,664.72 | 2,232.20 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 291,529 | 205,755 | 291,529 | 205,755 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 115,680 | 29,906 | 115,680 | 29,906 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 212,666 | 126,892 | 212,666 | 126,892 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 115,628 | 29,854 | 115,628 | 29,854 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,197,653 | 4,111,879 | 41,976.53 | 41,118.79 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 975,793 | 890,019 | 30,493.53 | 27,813.09 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 131,258 | 45,445 | 4,101.81 | 1,420.16 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 143,385 | 57,572 | 4,480.78 | 1,799.12 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 130,772 | 44,959 | 4,086.62 | 1,404.97 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 130,762 | 44,949 | 4,086.31 | 1,404.66 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 142,487 | 56,674 | 4,452.72 | 1,771.06 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 142,354 | 56,541 | 4,448.56 | 1,766.91 |
| map | retained | 100 | storage | 1 / calls | 1 | 96,496 | 11,050 | 96,496 | 11,050 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 208,766 | 122,992 | 208,766 | 122,992 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,907 | 126,133 | 211,907 | 126,133 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 292,134 | 206,360 | 292,134 | 206,360 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 115,650 | 29,876 | 115,650 | 29,876 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 291,918 | 206,144 | 291,918 | 206,144 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 115,663 | 29,889 | 115,663 | 29,889 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,680,819 | 1,595,045 | 52,525.59 | 49,845.16 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 293,214 | 207,401 | 2,932.14 | 2,074.01 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 169,464 | 83,651 | 5,295.75 | 2,614.09 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 127,383 | 41,570 | 5,095.32 | 1,662.80 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 137,255 | 51,442 | 5,490.20 | 2,057.68 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 212,717 | 126,943 | 212,717 | 126,943 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 230,448 | 144,674 | 230,448 | 144,674 |
| map | retained | 100 | values_full | 100 / entries | 1 | 194,132 | 108,319 | 1,941.32 | 1,083.19 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 137,226 | 51,413 | 4,288.31 | 1,606.66 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 137,108 | 51,295 | 5,484.32 | 2,051.80 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 197,143 | 111,330 | 197,143 | 111,330 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,722,455 | 9,636,642 | 972.25 | 963.66 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 197,172 | 111,359 | 197,172 | 111,359 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,812,476 | 9,726,663 | 981.25 | 972.67 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 414,734,372 | 413,876,632 | 41,473.44 | 41,387.66 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 2,949,001 | 2,863,227 | 92,156.28 | 89,475.84 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 635,958 | 550,145 | 19,873.69 | 17,192.03 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 348,404 | 262,595 | 348,404 | 262,595 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 345,951 | 260,142 | 345,951 | 260,142 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 500,070,125 | 499,982,458 | 50,007.01 | 49,998.25 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 518,482,170 | 517,624,430 | 51,848.22 | 51,762.44 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 456,597 | 370,784 | 14,268.66 | 11,587 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 629,674 | 543,861 | 19,677.31 | 16,995.66 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 693,934 | 608,160 | 693,934 | 608,160 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 359,577 | 273,803 | 359,577 | 273,803 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 3,435,321 | 3,349,547 | 107,353.78 | 104,673.34 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,151,843 | 2,066,069 | 67,245.09 | 64,564.66 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 2,315,660 | 2,229,886 | 72,364.38 | 69,683.94 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 252,755,467 | 252,667,800 | 25,275.55 | 25,266.78 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 266,401,383 | 265,543,643 | 26,640.14 | 26,554.36 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 197,162 | 111,349 | 197,162 | 111,349 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,802,312 | 9,716,499 | 980.23 | 971.65 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,440,822 | 5,355,009 | 1,087.95 | 1,070.79 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,802,459 | 9,716,646 | 980.25 | 971.66 |
| map | retained | 10,000 | first | 1 / calls | 1 | 197,662 | 111,849 | 197,662 | 111,849 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,622,274 | 10,536,461 | 1,062.23 | 1,053.65 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,891,734 | 9,805,921 | 989.17 | 980.59 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 500,310,389 | 500,222,685 | 50,031.04 | 50,022.27 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,351,878 | 1,266,065 | 42,246.19 | 39,564.53 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 428,614 | 342,801 | 428,614 | 342,801 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 428,719 | 342,910 | 428,719 | 342,910 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 345,890 | 260,081 | 345,890 | 260,081 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 345,768 | 259,955 | 345,768 | 259,955 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 691,786 | 606,012 | 691,786 | 606,012 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 698,625 | 612,851 | 698,625 | 612,851 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 97,992 | 12,546 | 97,992 | 12,546 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 629,897 | 544,084 | 19,684.28 | 17,002.62 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,012,292 | 9,926,479 | 1,001.23 | 992.65 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 306,951 | 221,138 | 9,592.22 | 6,910.56 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 575,163 | 489,350 | 17,973.84 | 15,292.19 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,401,568 | 10,315,755 | 1,040.16 | 1,031.58 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 571,932 | 486,119 | 17,872.88 | 15,191.22 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,924,582 | 6,838,769 | 692.46 | 683.88 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 293,762 | 207,949 | 9,180.06 | 6,498.41 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 486,087 | 400,278 | 15,190.22 | 12,508.69 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 457,962 | 372,153 | 14,311.31 | 11,629.78 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,208,464 | 7,122,651 | 720.85 | 712.27 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 399,263 | 313,450 | 12,476.97 | 9,795.31 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 457,943 | 372,130 | 14,310.72 | 11,629.06 |
| map | retained | 10,000 | last | 1 / calls | 1 | 366,216 | 280,403 | 366,216 | 280,403 |
| map | retained | 10,000 | len | 1 / calls | 1 | 97,990 | 12,544 | 97,990 | 12,544 |
| map | retained | 10,000 | new | 1 / calls | 1 | 249,159 | 161,853 | 249,159 | 161,853 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 295,633 | 209,859 | 295,633 | 209,859 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 533,825 | 448,051 | 533,825 | 448,051 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 527,845,159 | 526,105,422 | 52,784.52 | 52,610.54 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 691,096 | 605,322 | 691,096 | 605,322 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 697,935 | 612,161 | 697,935 | 612,161 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 664,267 | 578,458 | 20,758.34 | 18,076.81 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 635,273 | 549,460 | 19,852.28 | 17,170.62 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 486,454 | 400,645 | 15,201.69 | 12,520.16 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 457,354 | 371,545 | 14,292.31 | 11,610.78 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 663,083 | 577,274 | 20,721.34 | 18,039.81 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 633,941 | 548,132 | 19,810.66 | 17,129.12 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 530,415 | 444,641 | 530,415 | 444,641 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 359,874 | 274,100 | 359,874 | 274,100 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 693,887 | 608,113 | 693,887 | 608,113 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 359,522 | 273,748 | 359,522 | 273,748 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 499,588,420 | 498,730,680 | 49,958.84 | 49,873.07 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,937,286 | 1,851,512 | 60,540.19 | 57,859.75 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 401,024 | 315,211 | 12,532 | 9,850.34 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 574,677 | 488,864 | 17,958.66 | 15,277 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 400,538 | 314,725 | 12,516.81 | 9,835.16 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 400,528 | 314,715 | 12,516.50 | 9,834.84 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 574,041 | 488,228 | 17,938.78 | 15,257.12 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 573,646 | 487,833 | 17,926.44 | 15,244.78 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 96,496 | 11,050 | 96,496 | 11,050 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 692,217 | 606,443 | 692,217 | 606,443 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 698,657 | 612,883 | 698,657 | 612,883 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 611,022 | 525,248 | 611,022 | 525,248 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 359,854 | 274,080 | 359,854 | 274,080 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 610,805 | 525,031 | 610,805 | 525,031 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 359,858 | 274,084 | 359,858 | 274,084 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,322,276 | 2,236,502 | 72,571.12 | 69,890.69 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,792,640 | 19,706,827 | 1,979.26 | 1,970.68 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 338,595 | 252,782 | 10,581.09 | 7,899.44 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 456,089 | 370,276 | 14,252.78 | 11,571.12 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 629,121 | 543,308 | 19,660.03 | 16,978.38 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 693,938 | 608,164 | 693,938 | 608,164 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 721,091 | 635,317 | 721,091 | 635,317 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,961,858 | 9,876,045 | 996.19 | 987.60 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 306,357 | 220,544 | 9,573.66 | 6,892 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 629,184 | 543,371 | 19,662 | 16,980.34 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 195,973 | 110,160 | 195,973 | 110,160 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,314,763 | 95,228,950 | 953.15 | 952.29 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 196,002 | 110,189 | 196,002 | 110,189 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,214,784 | 96,128,971 | 962.15 | 961.29 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 5,569,714,550 | 5,561,308,698 | 55,697.15 | 55,613.09 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 3,218,823 | 3,133,049 | 100,588.22 | 97,907.78 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 801,473 | 715,660 | 25,046.03 | 22,364.38 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 354,447 | 268,638 | 354,447 | 268,638 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 347,531 | 261,722 | 347,531 | 261,722 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,047,622,491 | 5,047,534,824 | 50,476.22 | 50,475.35 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,616,528,102 | 5,608,122,250 | 56,165.28 | 56,081.22 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 541,191 | 455,378 | 16,912.22 | 14,230.56 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 794,392 | 708,579 | 24,824.75 | 22,143.09 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 709,014 | 623,240 | 709,014 | 623,240 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 356,580 | 270,806 | 356,580 | 270,806 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,821 | 8,978,047 | 283,244.41 | 280,563.97 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,301,150 | 2,215,376 | 71,910.94 | 69,230.50 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,952,001 | 2,866,227 | 92,250.03 | 89,569.59 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,564,209,644 | 2,564,121,977 | 25,642.10 | 25,641.22 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,093,319,909 | 3,084,914,057 | 30,933.20 | 30,849.14 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 195,992 | 110,179 | 195,992 | 110,179 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,114,620 | 96,028,807 | 961.15 | 960.29 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,518,265 | 52,432,452 | 1,050.34 | 1,048.63 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,114,767 | 96,028,954 | 961.15 | 960.29 |
| map | retained | 100,000 | first | 1 / calls | 1 | 196,492 | 110,679 | 196,492 | 110,679 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,314,582 | 104,228,769 | 1,043.15 | 1,042.29 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,014,042 | 96,928,229 | 970.14 | 969.28 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,048,591,536 | 5,048,503,832 | 50,485.92 | 50,485.04 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,549,098 | 4,463,285 | 142,159.31 | 139,477.66 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 434,657 | 348,844 | 434,657 | 348,844 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 434,762 | 348,953 | 434,762 | 348,953 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 347,470 | 261,661 | 347,470 | 261,661 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 347,348 | 261,535 | 347,348 | 261,535 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 707,634 | 621,860 | 707,634 | 621,860 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 693,188 | 607,414 | 693,188 | 607,414 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 97,992 | 12,546 | 97,992 | 12,546 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 794,615 | 708,802 | 24,831.72 | 22,150.06 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,214,600 | 98,128,787 | 982.15 | 981.29 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 376,760 | 290,947 | 11,773.75 | 9,092.09 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 667,993 | 582,180 | 20,874.78 | 18,193.12 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,936,179 | 101,850,366 | 1,019.36 | 1,018.50 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 592,445 | 506,632 | 18,513.91 | 15,832.25 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,420,522 | 67,334,709 | 674.21 | 673.35 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 285,222 | 199,409 | 8,913.19 | 6,231.53 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 582,681 | 496,872 | 18,208.78 | 15,527.25 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 542,014 | 456,205 | 16,937.94 | 14,256.41 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,055,059 | 69,969,246 | 700.55 | 699.69 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 499,032 | 413,219 | 15,594.75 | 12,913.09 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 542,537 | 456,724 | 16,954.28 | 14,272.62 |
| map | retained | 100,000 | last | 1 / calls | 1 | 369,281 | 283,468 | 369,281 | 283,468 |
| map | retained | 100,000 | len | 1 / calls | 1 | 97,990 | 12,544 | 97,990 | 12,544 |
| map | retained | 100,000 | new | 1 / calls | 1 | 249,159 | 161,853 | 249,159 | 161,853 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 291,721 | 205,947 | 291,721 | 205,947 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 537,449 | 451,675 | 537,449 | 451,675 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,913,799,844 | 6,896,742,736 | 69,138.00 | 68,967.43 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 706,944 | 621,170 | 706,944 | 621,170 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 692,498 | 606,724 | 692,498 | 606,724 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 840,861 | 755,052 | 26,276.91 | 23,595.38 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 799,867 | 714,054 | 24,995.84 | 22,314.19 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 582,781 | 496,972 | 18,211.91 | 15,530.38 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 541,858 | 456,049 | 16,933.06 | 14,251.53 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 839,390 | 753,581 | 26,230.94 | 23,549.41 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 798,221 | 712,412 | 24,944.41 | 22,262.88 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 545,879 | 460,105 | 545,879 | 460,105 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 356,877 | 271,103 | 356,877 | 271,103 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 708,967 | 623,193 | 708,967 | 623,193 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 356,525 | 270,751 | 356,525 | 270,751 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,905,324,411 | 5,896,918,559 | 59,053.24 | 58,969.19 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,038,983 | 1,953,209 | 63,718.22 | 61,037.78 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 494,810 | 408,997 | 15,462.81 | 12,781.16 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 667,765 | 581,952 | 20,867.66 | 18,186 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 494,324 | 408,511 | 15,447.62 | 12,765.97 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 494,314 | 408,501 | 15,447.31 | 12,765.66 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 666,871 | 581,058 | 20,839.72 | 18,158.06 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 666,734 | 580,921 | 20,835.44 | 18,153.78 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 96,496 | 11,050 | 96,496 | 11,050 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 708,065 | 622,291 | 708,065 | 622,291 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 693,220 | 607,446 | 693,220 | 607,446 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 626,545 | 540,771 | 626,545 | 540,771 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 357,344 | 271,570 | 357,344 | 271,570 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 626,269 | 540,495 | 626,269 | 540,495 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 356,861 | 271,087 | 356,861 | 271,087 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,958,636 | 2,872,862 | 92,457.38 | 89,776.94 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,014,948 | 195,929,135 | 1,960.15 | 1,959.29 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 408,404 | 322,591 | 12,762.62 | 10,080.97 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 540,683 | 454,870 | 16,896.34 | 14,214.69 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 794,069 | 708,256 | 24,814.66 | 22,133 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 709,018 | 623,244 | 709,018 | 623,244 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 712,657 | 626,883 | 712,657 | 626,883 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,714,166 | 97,628,353 | 977.14 | 976.28 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 376,166 | 290,353 | 11,755.19 | 9,073.53 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 793,902 | 708,089 | 24,809.44 | 22,127.78 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 207,513 | 121,598 | 207,513 | 121,598 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 284,815 | 198,900 | 2,848.15 | 1,989 |
| map | stable | 100 | any_first | 1 / entries | 1 | 207,542 | 121,627 | 207,542 | 121,627 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 285,736 | 199,821 | 2,857.36 | 1,998.21 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,629,869 | 2,543,756 | 26,298.69 | 25,437.56 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 869,637 | 783,524 | 27,176.16 | 24,485.12 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 234,136 | 148,221 | 9,365.44 | 5,928.84 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 193,568 | 107,653 | 193,568 | 107,653 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 196,619 | 110,704 | 196,619 | 110,704 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,391,746 | 5,303,734 | 53,917.46 | 53,037.34 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,338,198 | 5,252,085 | 53,381.98 | 52,520.85 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 218,449 | 132,534 | 8,737.96 | 5,301.36 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 227,992 | 142,077 | 9,119.68 | 5,683.08 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 382,381 | 296,268 | 382,381 | 296,268 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 205,433 | 119,320 | 205,433 | 119,320 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,747,139 | 1,661,026 | 54,598.09 | 51,907.06 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,755,424 | 1,669,311 | 54,857 | 52,165.97 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,060,426 | 1,974,313 | 64,388.31 | 61,697.28 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,711,573 | 2,623,561 | 27,115.73 | 26,235.61 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,657,072 | 2,570,959 | 26,570.72 | 25,709.59 |
| map | stable | 100 | find_first | 1 / entries | 1 | 207,532 | 121,617 | 207,532 | 121,617 |
| map | stable | 100 | find_last | 100 / entries | 1 | 285,472 | 199,557 | 2,854.72 | 1,995.57 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 243,993 | 158,078 | 4,784.18 | 3,099.57 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 285,619 | 199,704 | 2,856.19 | 1,997.04 |
| map | stable | 100 | first | 1 / calls | 1 | 208,032 | 122,117 | 208,032 | 122,117 |
| map | stable | 100 | fold | 100 / entries | 1 | 293,643 | 207,728 | 2,936.43 | 2,077.28 |
| map | stable | 100 | for_each | 100 / entries | 1 | 285,803 | 199,888 | 2,858.03 | 1,998.88 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,197,758 | 5,109,759 | 51,977.58 | 51,097.59 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 670,368 | 584,453 | 20,949 | 18,264.16 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 193,896 | 107,981 | 193,896 | 107,981 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 193,990 | 108,075 | 193,990 | 108,075 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 196,561 | 110,646 | 196,561 | 110,646 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 196,450 | 110,535 | 196,450 | 110,535 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 377,900 | 291,787 | 377,900 | 291,787 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 381,440 | 295,327 | 381,440 | 295,327 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 178,922 | 93,245 | 178,922 | 93,245 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 228,159 | 142,244 | 9,126.36 | 5,689.76 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 287,561 | 201,646 | 2,875.61 | 2,016.46 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 228,227 | 142,312 | 7,132.09 | 4,447.25 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 234,020 | 148,105 | 7,313.12 | 4,628.28 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 297,274 | 211,359 | 2,972.74 | 2,113.59 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 238,218 | 152,303 | 7,444.31 | 4,759.47 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 255,248 | 169,333 | 2,552.48 | 1,693.33 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 216,506 | 130,591 | 6,765.81 | 4,080.97 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 225,154 | 139,239 | 9,006.16 | 5,569.56 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 219,768 | 133,853 | 8,790.72 | 5,354.12 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 263,153 | 177,238 | 2,631.53 | 1,772.38 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 224,771 | 138,856 | 7,024.09 | 4,339.25 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 219,478 | 133,563 | 8,779.12 | 5,342.52 |
| map | stable | 100 | last | 1 / calls | 1 | 211,051 | 125,136 | 211,051 | 125,136 |
| map | stable | 100 | len | 1 / calls | 1 | 178,920 | 93,243 | 178,920 | 93,243 |
| map | stable | 100 | new | 1 / calls | 1 | 406,526 | 318,928 | 406,526 | 318,928 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 388,079 | 301,966 | 388,079 | 301,966 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,969 | 294,856 | 380,969 | 294,856 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,257,863 | 5,171,959 | 52,578.63 | 51,719.59 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 377,210 | 291,097 | 377,210 | 291,097 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 380,750 | 294,637 | 380,750 | 294,637 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 242,936 | 157,021 | 9,717.44 | 6,280.84 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 236,586 | 150,671 | 9,463.44 | 6,026.84 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 225,425 | 139,510 | 9,017 | 5,580.40 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 219,538 | 133,623 | 8,781.52 | 5,344.92 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 241,802 | 155,887 | 9,672.08 | 6,235.48 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 235,861 | 149,946 | 9,434.44 | 5,997.84 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 468,302 | 382,189 | 468,302 | 382,189 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 205,430 | 119,317 | 205,430 | 119,317 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 382,334 | 296,221 | 382,334 | 296,221 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 205,378 | 119,265 | 205,378 | 119,265 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,894,311 | 4,808,198 | 48,943.11 | 48,081.98 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,261,338 | 1,175,225 | 39,416.81 | 36,725.78 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 221,845 | 135,930 | 6,932.66 | 4,247.81 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 233,796 | 147,881 | 7,306.12 | 4,621.28 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 221,359 | 135,444 | 6,917.47 | 4,232.62 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 221,349 | 135,434 | 6,917.16 | 4,232.31 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 232,898 | 146,983 | 7,278.06 | 4,593.22 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 232,765 | 146,850 | 7,273.91 | 4,589.06 |
| map | stable | 100 | storage | 1 / calls | 1 | 177,435 | 91,758 | 177,435 | 91,758 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 378,434 | 292,321 | 378,434 | 292,321 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 381,471 | 295,358 | 381,471 | 295,358 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 469,925 | 383,812 | 469,925 | 383,812 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 205,634 | 119,521 | 205,634 | 119,521 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 469,475 | 383,362 | 469,475 | 383,362 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 205,413 | 119,300 | 205,413 | 119,300 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,060,210 | 1,974,097 | 64,381.56 | 61,690.53 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 385,709 | 299,794 | 3,857.09 | 2,997.94 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 259,871 | 173,956 | 8,120.97 | 5,436.12 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 217,970 | 132,055 | 8,718.80 | 5,282.20 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 227,662 | 141,747 | 9,106.48 | 5,669.88 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 382,385 | 296,272 | 382,385 | 296,272 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 407,068 | 320,955 | 407,068 | 320,955 |
| map | stable | 100 | values_full | 100 / entries | 1 | 286,627 | 200,712 | 2,866.27 | 2,007.12 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 227,633 | 141,718 | 7,113.53 | 4,428.69 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 227,519 | 141,604 | 9,100.76 | 5,664.16 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 210,346 | 124,431 | 210,346 | 124,431 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,133,034 | 10,047,119 | 1,013.30 | 1,004.71 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 210,375 | 124,460 | 210,375 | 124,460 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,223,055 | 10,137,140 | 1,022.31 | 1,013.71 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 467,003,469 | 466,142,339 | 46,700.35 | 46,614.23 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 3,418,506 | 3,332,393 | 106,828.31 | 104,137.28 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 250,553 | 164,638 | 7,829.78 | 5,144.94 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 201,943 | 115,784 | 201,943 | 115,784 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 199,490 | 113,331 | 199,490 | 113,331 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 595,676,510 | 595,588,482 | 59,567.65 | 59,558.85 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 614,171,364 | 613,310,234 | 61,417.14 | 61,331.02 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 231,456 | 145,541 | 7,233 | 4,548.16 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 244,269 | 158,354 | 7,633.41 | 4,948.56 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 627,090 | 540,977 | 627,090 | 540,977 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 212,815 | 126,702 | 212,815 | 126,702 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 3,929,471 | 3,843,358 | 122,795.97 | 120,104.94 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,565,993 | 2,479,880 | 80,187.28 | 77,496.25 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 2,807,033 | 2,720,920 | 87,719.78 | 85,028.75 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 297,063,012 | 296,974,984 | 29,706.30 | 29,697.50 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 309,654,546 | 308,793,416 | 30,965.45 | 30,879.34 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 210,365 | 124,450 | 210,365 | 124,450 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,212,891 | 10,126,976 | 1,021.29 | 1,012.70 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,691,321 | 5,605,406 | 1,138.04 | 1,120.86 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,213,038 | 10,127,123 | 1,021.30 | 1,012.71 |
| map | stable | 10,000 | first | 1 / calls | 1 | 210,865 | 124,950 | 210,865 | 124,950 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,032,853 | 10,946,938 | 1,103.29 | 1,094.69 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,302,313 | 10,216,398 | 1,030.23 | 1,021.64 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 595,539,623 | 595,451,569 | 59,553.96 | 59,545.16 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,630,210 | 1,544,295 | 50,944.06 | 48,259.22 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 202,009 | 116,094 | 202,009 | 116,094 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 202,362 | 116,203 | 202,362 | 116,203 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 199,429 | 113,270 | 199,429 | 113,270 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 199,059 | 113,144 | 199,059 | 113,144 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 624,613 | 538,500 | 624,613 | 538,500 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 631,452 | 545,339 | 631,452 | 545,339 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 178,935 | 93,267 | 178,935 | 93,267 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 244,492 | 158,577 | 7,640.38 | 4,955.53 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,422,871 | 10,336,956 | 1,042.29 | 1,033.70 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 240,850 | 154,935 | 7,526.56 | 4,841.72 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 269,062 | 183,147 | 8,408.19 | 5,723.34 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,843,817 | 10,757,902 | 1,084.38 | 1,075.79 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 265,831 | 179,916 | 8,307.22 | 5,622.38 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,375,377 | 7,289,462 | 737.54 | 728.95 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 227,837 | 141,922 | 7,119.91 | 4,435.06 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 261,572 | 175,305 | 8,174.12 | 5,478.28 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 233,069 | 146,910 | 7,283.41 | 4,590.94 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,690,929 | 7,605,014 | 769.09 | 760.50 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 253,338 | 167,423 | 7,916.81 | 5,231.97 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 232,802 | 146,887 | 7,275.06 | 4,590.22 |
| map | stable | 10,000 | last | 1 / calls | 1 | 219,611 | 133,696 | 219,611 | 133,696 |
| map | stable | 10,000 | len | 1 / calls | 1 | 178,933 | 93,265 | 178,933 | 93,265 |
| map | stable | 10,000 | new | 1 / calls | 1 | 406,806 | 319,164 | 406,806 | 319,164 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,882 | 302,769 | 388,882 | 302,769 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 467,074 | 380,961 | 467,074 | 380,961 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 602,424,805 | 600,678,063 | 60,242.48 | 60,067.81 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 623,923 | 537,810 | 623,923 | 537,810 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 630,762 | 544,649 | 630,762 | 544,649 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 444,724 | 358,457 | 13,897.62 | 11,201.78 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 415,104 | 329,189 | 12,972 | 10,287.16 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 261,939 | 175,672 | 8,185.59 | 5,489.75 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 232,461 | 146,302 | 7,264.41 | 4,571.94 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 443,540 | 357,273 | 13,860.62 | 11,164.78 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 414,020 | 327,861 | 12,938.12 | 10,245.66 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 463,560 | 377,447 | 463,560 | 377,447 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 213,112 | 126,999 | 213,112 | 126,999 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 627,043 | 540,930 | 627,043 | 540,930 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 212,760 | 126,647 | 212,760 | 126,647 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 576,992,996 | 576,131,866 | 57,699.30 | 57,613.19 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,356,369 | 2,270,256 | 73,636.53 | 70,945.50 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 255,099 | 169,184 | 7,971.84 | 5,287 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 268,576 | 182,661 | 8,393 | 5,708.16 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 254,613 | 168,698 | 7,956.66 | 5,271.81 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 254,603 | 168,688 | 7,956.34 | 5,271.50 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 267,940 | 182,025 | 8,373.12 | 5,688.28 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 267,545 | 181,630 | 8,360.78 | 5,675.94 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 177,439 | 91,771 | 177,439 | 91,771 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 625,148 | 539,035 | 625,148 | 539,035 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 631,484 | 545,371 | 631,484 | 545,371 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 464,271 | 378,158 | 464,271 | 378,158 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 213,092 | 126,979 | 213,092 | 126,979 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 464,054 | 377,941 | 464,054 | 377,941 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 213,096 | 126,983 | 213,096 | 126,983 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,813,424 | 2,727,311 | 87,919.50 | 85,228.47 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,203,219 | 20,117,304 | 2,020.32 | 2,011.73 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 272,494 | 186,579 | 8,515.44 | 5,830.59 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 230,948 | 145,033 | 7,217.12 | 4,532.28 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 243,716 | 157,801 | 7,616.12 | 4,931.28 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 627,094 | 540,981 | 627,094 | 540,981 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 824,687 | 738,574 | 824,687 | 738,574 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,372,437 | 10,286,522 | 1,037.24 | 1,028.65 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 240,256 | 154,341 | 7,508 | 4,823.16 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 243,779 | 157,864 | 7,618.09 | 4,933.25 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 209,176 | 123,261 | 209,176 | 123,261 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,524,654 | 98,438,739 | 985.25 | 984.39 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 209,205 | 123,290 | 209,205 | 123,290 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,424,675 | 99,338,760 | 994.25 | 993.39 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 6,151,416,202 | 6,142,977,128 | 61,514.16 | 61,429.77 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 3,639,286 | 3,553,173 | 113,727.69 | 111,036.66 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 256,068 | 170,153 | 8,002.12 | 5,317.28 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 207,986 | 121,827 | 207,986 | 121,827 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 201,070 | 114,911 | 201,070 | 114,911 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,069,056,155 | 6,068,968,127 | 60,690.56 | 60,689.68 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,214,051,879 | 6,205,612,805 | 62,140.52 | 62,056.13 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 236,050 | 150,135 | 7,376.56 | 4,691.72 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 248,987 | 163,072 | 7,780.84 | 5,096 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 642,170 | 556,057 | 642,170 | 556,057 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,818 | 123,705 | 209,818 | 123,705 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,971 | 8,671,858 | 273,686.59 | 270,995.56 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,715,300 | 2,629,187 | 84,853.12 | 82,162.09 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,445,625 | 3,359,512 | 107,675.78 | 104,984.75 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,072,867,250 | 3,072,779,222 | 30,728.67 | 30,727.79 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,166,167,047 | 3,157,727,973 | 31,661.67 | 31,577.28 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 209,195 | 123,280 | 209,195 | 123,280 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,324,511 | 99,238,596 | 993.25 | 992.39 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,171,204 | 54,085,289 | 1,083.40 | 1,081.68 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,324,658 | 99,238,743 | 993.25 | 992.39 |
| map | stable | 100,000 | first | 1 / calls | 1 | 209,695 | 123,780 | 209,695 | 123,780 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,524,473 | 107,438,558 | 1,075.24 | 1,074.39 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,223,933 | 100,138,018 | 1,002.24 | 1,001.38 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,066,206,662 | 6,066,118,608 | 60,662.07 | 60,661.19 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,627,430 | 1,541,515 | 50,857.19 | 48,172.34 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 208,052 | 122,137 | 208,052 | 122,137 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 208,405 | 122,246 | 208,405 | 122,246 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 201,009 | 114,850 | 201,009 | 114,850 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 200,639 | 114,724 | 200,639 | 114,724 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 640,461 | 554,348 | 640,461 | 554,348 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 626,015 | 539,902 | 626,015 | 539,902 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 178,935 | 93,267 | 178,935 | 93,267 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 249,210 | 163,295 | 7,787.81 | 5,102.97 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,424,491 | 101,338,576 | 1,014.24 | 1,013.39 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 230,659 | 144,744 | 7,208.09 | 4,523.25 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 281,881 | 195,848 | 8,808.78 | 6,120.25 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,456,419 | 105,370,386 | 1,054.56 | 1,053.70 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 286,327 | 200,294 | 8,947.72 | 6,259.19 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,024,565 | 70,938,650 | 710.25 | 709.39 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 219,297 | 133,382 | 6,853.03 | 4,168.19 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 275,780 | 189,865 | 8,618.12 | 5,933.28 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 237,121 | 150,962 | 7,410.03 | 4,717.56 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,969,451 | 73,883,418 | 739.69 | 738.83 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 273,090 | 187,057 | 8,534.06 | 5,845.53 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 237,396 | 151,481 | 7,418.62 | 4,733.78 |
| map | stable | 100,000 | last | 1 / calls | 1 | 222,676 | 136,761 | 222,676 | 136,761 |
| map | stable | 100,000 | len | 1 / calls | 1 | 178,933 | 93,265 | 178,933 | 93,265 |
| map | stable | 100,000 | new | 1 / calls | 1 | 406,806 | 319,164 | 406,806 | 319,164 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,970 | 298,857 | 384,970 | 298,857 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,698 | 384,585 | 470,698 | 384,585 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,732,830,228 | 7,715,703,283 | 77,328.30 | 77,157.03 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 639,771 | 553,658 | 639,771 | 553,658 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 625,325 | 539,212 | 625,325 | 539,212 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 538,932 | 453,017 | 16,841.62 | 14,156.78 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 499,698 | 413,783 | 15,615.56 | 12,930.72 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 277,055 | 191,140 | 8,657.97 | 5,973.12 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 236,965 | 150,806 | 7,405.16 | 4,712.69 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 538,422 | 452,507 | 16,825.69 | 14,140.84 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 498,300 | 412,141 | 15,571.88 | 12,879.41 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 479,024 | 392,911 | 479,024 | 392,911 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 210,115 | 124,002 | 210,115 | 124,002 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 642,123 | 556,010 | 642,123 | 556,010 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 209,763 | 123,650 | 209,763 | 123,650 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,680,700,104 | 6,672,261,030 | 66,807.00 | 66,722.61 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,398,246 | 2,312,133 | 74,945.19 | 72,254.16 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 268,874 | 182,841 | 8,402.31 | 5,713.78 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 281,653 | 195,620 | 8,801.66 | 6,113.12 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 268,388 | 182,355 | 8,387.12 | 5,698.59 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 268,378 | 182,345 | 8,386.81 | 5,698.28 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 280,759 | 194,726 | 8,773.72 | 6,085.19 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 280,622 | 194,589 | 8,769.44 | 6,080.91 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 177,439 | 91,771 | 177,439 | 91,771 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 640,996 | 554,883 | 640,996 | 554,883 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 626,047 | 539,934 | 626,047 | 539,934 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 479,794 | 393,681 | 479,794 | 393,681 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 210,582 | 124,469 | 210,582 | 124,469 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 479,518 | 393,405 | 479,518 | 393,405 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 210,099 | 123,986 | 210,099 | 123,986 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,452,035 | 3,365,922 | 107,876.09 | 105,185.06 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,224,839 | 199,138,924 | 1,992.25 | 1,991.39 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 262,303 | 176,388 | 8,196.97 | 5,512.12 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 235,542 | 149,627 | 7,360.69 | 4,675.84 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 248,664 | 162,749 | 7,770.75 | 5,085.91 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 642,174 | 556,061 | 642,174 | 556,061 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 816,253 | 730,140 | 816,253 | 730,140 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,924,057 | 100,838,142 | 1,009.24 | 1,008.38 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 230,065 | 144,150 | 7,189.53 | 4,504.69 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 248,497 | 162,582 | 7,765.53 | 5,080.69 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 326,000 | 240,187 | 10,187.50 | 7,505.84 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 109,597 | 23,784 | 109,597 | 23,784 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 104,130 | 18,317 | 104,130 | 18,317 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,440,217 | 1,354,404 | 45,006.78 | 42,325.12 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 212,655 | 126,943 | 212,655 | 126,943 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 341,285 | 255,472 | 10,665.16 | 7,983.50 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 109,702 | 23,889 | 109,702 | 23,889 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 104,637 | 18,824 | 104,637 | 18,824 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 243,482 | 157,669 | 2,434.82 | 1,576.69 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 242,085 | 156,272 | 2,420.85 | 1,562.72 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,795,273 | 1,708,964 | 56,102.28 | 53,405.12 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 222,889 | 136,814 | 222,889 | 136,814 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 97,900 | 12,454 | 97,900 | 12,454 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 115,737 | 29,924 | 115,737 | 29,924 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 148,019 | 62,206 | 4,625.59 | 1,943.94 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 191,967 | 106,154 | 1,919.67 | 1,061.54 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 243,543 | 157,730 | 2,435.43 | 1,577.30 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 190,614 | 104,801 | 1,906.14 | 1,048.01 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 242,059 | 156,246 | 2,420.59 | 1,562.46 |
| node-store | retained | 100 | len | 1 / call | 1 | 97,909 | 12,463 | 97,909 | 12,463 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,056,668 | 4,970,807 | 50,566.68 | 49,708.07 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,568,546 | 2,482,733 | 80,267.06 | 77,585.41 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,996 | 41,139 | 126,996 | 41,139 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 339,059 | 253,347 | 339,059 | 253,347 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 114,780 | 28,967 | 114,780 | 28,967 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 243,832 | 157,754 | 243,832 | 157,754 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 240,894 | 155,070 | 240,894 | 155,070 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 222,532 | 136,719 | 2,225.32 | 1,367.19 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 263,701 | 177,888 | 2,637.01 | 1,778.88 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 231,102 | 145,278 | 231,102 | 145,278 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 93,283 | 7,837 | 93,283 | 7,837 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,713,292 | 1,627,496 | 53,540.38 | 50,859.25 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 353,659 | 267,602 | 353,659 | 267,602 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 268,092 | 182,035 | 268,092 | 182,035 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 4,241,578 | 4,155,498 | 132,549.31 | 129,859.31 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 618,987 | 532,907 | 618,987 | 532,907 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,728,577 | 1,642,781 | 54,018.03 | 51,336.91 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 353,755 | 267,698 | 353,755 | 267,698 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 348,581 | 262,524 | 348,581 | 262,524 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,202,077 | 15,116,020 | 1,520.21 | 1,511.60 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,101,795 | 15,015,738 | 1,510.18 | 1,501.57 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 2,525,949 | 2,439,868 | 78,935.91 | 76,245.88 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 866,074 | 779,621 | 866,074 | 779,621 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 98,392 | 12,705 | 98,392 | 12,705 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 363,352 | 277,295 | 363,352 | 277,295 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 385,071 | 299,014 | 12,033.47 | 9,344.19 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,954,679 | 9,868,622 | 995.47 | 986.86 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,202,138 | 15,116,081 | 1,520.21 | 1,511.61 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,854,439 | 9,768,382 | 985.44 | 976.84 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,101,769 | 15,015,712 | 1,510.18 | 1,501.57 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 98,401 | 12,714 | 98,401 | 12,714 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 540,342,848 | 538,624,983 | 54,034.28 | 53,862.50 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,659,300 | 8,573,220 | 270,603.12 | 267,913.12 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 369,276 | 283,196 | 369,276 | 283,196 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,110,268 | 1,024,188 | 1,110,268 | 1,024,188 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 362,389 | 276,332 | 362,389 | 276,332 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 583,758 | 497,804 | 583,758 | 497,804 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 496,491 | 410,548 | 496,491 | 410,548 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,621,459 | 13,535,402 | 1,362.15 | 1,353.54 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,773,586 | 17,687,529 | 1,777.36 | 1,768.75 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 317,824 | 231,881 | 317,824 | 231,881 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 93,775 | 8,088 | 93,775 | 8,088 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,519,294 | 4,433,231 | 141,227.94 | 138,538.47 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 271,027 | 184,970 | 271,027 | 184,970 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 345,394 | 259,344 | 345,394 | 259,344 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,326,611 | 12,240,527 | 385,206.59 | 382,516.47 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 696,307 | 610,237 | 696,307 | 610,237 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,534,579 | 6,448,516 | 204,205.59 | 201,516.12 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 271,132 | 185,075 | 271,132 | 185,075 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 425,892 | 339,842 | 425,892 | 339,842 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,771,003 | 149,684,953 | 1,497.71 | 1,496.85 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,770,844 | 148,684,794 | 1,487.71 | 1,486.85 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,539,026 | 2,452,945 | 79,344.56 | 76,654.53 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 856,512 | 770,079 | 856,512 | 770,079 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 98,376 | 12,686 | 98,376 | 12,686 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 283,391 | 197,341 | 283,391 | 197,341 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 465,055 | 379,005 | 14,532.97 | 11,843.91 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,290,480 | 97,204,430 | 972.90 | 972.04 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,771,064 | 149,685,014 | 1,497.71 | 1,496.85 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,290,799 | 96,204,749 | 962.91 | 962.05 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,770,818 | 148,684,768 | 1,487.71 | 1,486.85 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 98,385 | 12,695 | 98,385 | 12,695 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,531,583,088 | 5,514,758,516 | 55,315.83 | 55,147.59 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 25,136,485 | 25,050,401 | 785,515.16 | 782,825.03 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 289,445 | 203,346 | 289,445 | 203,346 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,758,089 | 1,672,019 | 1,758,089 | 1,672,019 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 282,543 | 196,493 | 282,543 | 196,493 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 498,660 | 412,706 | 498,660 | 412,706 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 568,345 | 482,520 | 568,345 | 482,520 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 133,658,256 | 133,572,206 | 1,336.58 | 1,335.72 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 176,042,628 | 175,956,578 | 1,760.43 | 1,759.57 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 320,033 | 234,208 | 320,033 | 234,208 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 93,759 | 8,069 | 93,759 | 8,069 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 628,142 | 542,227 | 19,629.44 | 16,944.59 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 199,716 | 113,801 | 199,716 | 113,801 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 194,236 | 108,321 | 194,236 | 108,321 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,058,602 | 1,972,416 | 64,331.31 | 61,638 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 390,128 | 303,942 | 390,128 | 303,942 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 667,835 | 581,920 | 20,869.84 | 18,185 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 199,821 | 113,906 | 199,821 | 113,906 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 194,838 | 108,923 | 194,838 | 108,923 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 337,755 | 251,840 | 3,377.55 | 2,518.40 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 336,362 | 250,447 | 3,363.62 | 2,504.47 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,168,466 | 2,081,910 | 67,764.56 | 65,059.69 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 392,027 | 305,722 | 392,027 | 305,722 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 179,018 | 93,350 | 179,018 | 93,350 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 205,829 | 119,914 | 205,829 | 119,914 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 238,951 | 153,036 | 7,467.22 | 4,782.38 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 286,048 | 200,133 | 2,860.48 | 2,001.33 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 337,816 | 251,901 | 3,378.16 | 2,519.01 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 284,693 | 198,778 | 2,846.93 | 1,987.78 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 336,336 | 250,421 | 3,363.36 | 2,504.21 |
| node-store | stable | 100 | len | 1 / call | 1 | 179,027 | 93,359 | 179,027 | 93,359 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,448,961 | 5,362,773 | 54,489.61 | 53,627.73 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,033,530 | 2,947,344 | 94,797.81 | 92,104.50 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 217,062 | 130,866 | 217,062 | 130,866 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 515,195 | 429,009 | 515,195 | 429,009 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 204,858 | 118,943 | 204,858 | 118,943 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 359,854 | 273,420 | 359,854 | 273,420 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 353,294 | 266,860 | 353,294 | 266,860 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 331,535 | 245,620 | 3,315.35 | 2,456.20 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 393,555 | 307,640 | 3,935.55 | 3,076.40 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 340,161 | 253,727 | 340,161 | 253,727 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 174,290 | 88,622 | 174,290 | 88,622 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,408,506 | 1,322,100 | 44,015.81 | 41,315.62 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 207,409 | 120,990 | 207,409 | 120,990 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 202,173 | 115,748 | 202,173 | 115,748 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 5,091,303 | 5,004,870 | 159,103.22 | 156,402.19 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 724,020 | 637,565 | 724,020 | 637,565 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,448,199 | 1,361,793 | 45,256.22 | 42,556.03 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 207,510 | 121,104 | 207,510 | 121,104 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 202,775 | 116,350 | 202,775 | 116,350 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,783,668 | 15,697,230 | 1,578.37 | 1,569.72 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,683,270 | 15,596,832 | 1,568.33 | 1,559.68 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 2,952,933 | 2,866,496 | 92,279.16 | 89,578 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 956,360 | 869,672 | 956,360 | 869,672 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 179,721 | 93,695 | 179,721 | 93,695 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 217,442 | 131,017 | 217,442 | 131,017 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 400,699 | 314,274 | 12,521.84 | 9,821.06 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,481,615 | 10,395,177 | 1,048.16 | 1,039.52 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,783,729 | 15,697,291 | 1,578.37 | 1,569.73 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,381,255 | 10,294,817 | 1,038.13 | 1,029.48 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,683,244 | 15,596,806 | 1,568.32 | 1,559.68 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 179,730 | 93,704 | 179,730 | 93,704 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 639,676,226 | 637,954,084 | 63,967.62 | 63,795.41 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,619,405 | 9,532,997 | 300,606.41 | 297,906.16 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 223,274 | 136,817 | 223,274 | 136,817 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,226,041 | 1,139,586 | 1,226,041 | 1,139,586 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 216,499 | 130,074 | 216,499 | 130,074 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 515,352 | 429,171 | 515,352 | 429,171 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 518,331 | 432,026 | 518,331 | 432,026 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 16,218,969 | 16,132,531 | 1,621.90 | 1,613.25 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 23,101,443 | 23,015,005 | 2,310.14 | 2,301.50 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 343,320 | 257,015 | 343,320 | 257,015 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 174,999 | 88,958 | 174,999 | 88,958 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 853,219 | 766,931 | 26,663.09 | 23,966.59 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 205,109 | 118,702 | 205,109 | 118,702 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 199,249 | 112,830 | 199,249 | 112,830 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,100,920 | 13,014,474 | 409,403.75 | 406,702.31 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 801,486 | 715,164 | 801,486 | 715,164 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 892,912 | 806,624 | 27,903.50 | 25,207 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 205,214 | 118,807 | 205,214 | 118,807 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 200,196 | 113,777 | 200,196 | 113,777 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,763,299 | 154,676,880 | 1,547.63 | 1,546.77 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,763,000 | 153,676,581 | 1,537.63 | 1,536.77 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,038,968 | 2,952,317 | 94,967.75 | 92,259.91 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 954,516 | 867,723 | 954,516 | 867,723 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 179,514 | 93,592 | 179,514 | 93,592 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 217,591 | 131,172 | 217,591 | 131,172 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 400,326 | 313,907 | 12,510.19 | 9,809.59 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,733,319 | 101,646,900 | 1,017.33 | 1,016.47 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,763,360 | 154,676,941 | 1,547.63 | 1,546.77 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,732,837 | 100,646,418 | 1,007.33 | 1,006.46 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,762,974 | 153,676,555 | 1,537.63 | 1,536.77 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 179,523 | 93,601 | 179,523 | 93,601 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,569,082,926 | 6,552,203,736 | 65,690.83 | 65,522.04 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,803,037 | 23,716,725 | 743,844.91 | 741,147.66 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 223,720 | 137,280 | 223,720 | 137,280 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,874,644 | 1,788,208 | 1,874,644 | 1,788,208 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 216,407 | 129,988 | 216,407 | 129,988 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 523,292 | 437,125 | 523,292 | 437,125 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 511,567 | 425,262 | 511,567 | 425,262 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,943,755 | 158,857,336 | 1,589.44 | 1,588.57 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,032,760 | 226,946,341 | 2,270.33 | 2,269.46 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 346,806 | 260,501 | 346,806 | 260,501 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 174,786 | 88,864 | 174,786 | 88,864 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,900,033 | 1,814,168 | 59,376.03 | 56,692.75 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 321,209 | 235,313 | 321,209 | 235,313 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 208,237 | 122,341 | 208,237 | 122,341 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 97,826 | 12,380 | 97,826 | 12,380 |
| rtree | retained | 100 | len | 1 / call | 1 | 97,832 | 12,386 | 97,832 | 12,386 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,801,277 | 3,714,803 | 38,012.77 | 37,148.03 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,558,133 | 1,471,328 | 48,691.66 | 45,979 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 206,111 | 120,215 | 206,111 | 120,215 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 206,111 | 120,215 | 206,111 | 120,215 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 100,294 | 14,398 | 100,294 | 14,398 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 100,048 | 14,152 | 100,048 | 14,152 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 206,346 | 120,450 | 206,346 | 120,450 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 116,699 | 30,886 | 116,699 | 30,886 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 104,441 | 18,628 | 104,441 | 18,628 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 391,531 | 304,882 | 3,915.31 | 3,048.82 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 342,311 | 255,538 | 3,423.11 | 2,555.38 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 329,897 | 243,248 | 3,298.97 | 2,432.48 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 908,158 | 821,509 | 9,081.58 | 8,215.09 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 316,654 | 229,881 | 3,166.54 | 2,298.81 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 121,353 | 35,540 | 121,353 | 35,540 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 103,149 | 17,336 | 103,149 | 17,336 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 171,824 | 85,881 | 171,824 | 85,881 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,897,843 | 3,811,152 | 121,807.59 | 119,098.50 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,050,522 | 964,626 | 1,050,522 | 964,626 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,045,522 | 959,626 | 1,045,522 | 959,626 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 97,946 | 12,500 | 97,946 | 12,500 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 97,952 | 12,506 | 97,952 | 12,506 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 939,085,722 | 937,240,154 | 93,908.57 | 93,724.02 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 8,099,369 | 8,006,370 | 253,105.28 | 250,199.06 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 963,371 | 877,475 | 963,371 | 877,475 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 963,371 | 877,475 | 963,371 | 877,475 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 180,303 | 94,407 | 180,303 | 94,407 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 180,057 | 94,161 | 180,057 | 94,161 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 963,251 | 877,355 | 963,251 | 877,355 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 862,986 | 776,341 | 862,986 | 776,341 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 184,901 | 99,092 | 184,901 | 99,092 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 54,540,701 | 54,447,546 | 5,454.07 | 5,444.75 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 48,017,601 | 47,924,047 | 4,801.76 | 4,792.40 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 47,938,427 | 47,845,262 | 4,793.84 | 4,784.53 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 101,416,126 | 101,322,971 | 10,141.61 | 10,132.30 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 45,766,410 | 45,672,619 | 4,576.64 | 4,567.26 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 958,535 | 871,890 | 958,535 | 871,890 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 183,384 | 97,575 | 183,384 | 97,575 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 981,658 | 894,748 | 981,658 | 894,748 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 4,479,921 | 4,393,334 | 139,997.53 | 137,291.69 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,602,366 | 1,516,470 | 1,602,366 | 1,516,470 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,225,010 | 1,139,114 | 1,225,010 | 1,139,114 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 97,946 | 12,500 | 97,946 | 12,500 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 97,952 | 12,506 | 97,952 | 12,506 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 14,962,033,146 | 14,943,905,298 | 149,620.33 | 149,439.05 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 27,553,794 | 27,459,825 | 861,056.06 | 858,119.53 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,927,074 | 2,839,958 | 2,927,074 | 2,839,958 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,927,074 | 2,839,958 | 2,927,074 | 2,839,958 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 180,478 | 94,582 | 180,478 | 94,582 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 180,453 | 94,557 | 180,453 | 94,557 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,925,225 | 2,838,362 | 2,925,225 | 2,838,362 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 866,158 | 779,399 | 866,158 | 779,399 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 185,021 | 99,212 | 185,021 | 99,212 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 549,781,479 | 549,688,791 | 5,497.81 | 5,496.89 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 484,064,220 | 483,970,932 | 4,840.64 | 4,839.71 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 486,098,569 | 486,005,261 | 4,860.99 | 4,860.05 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 988,241,759 | 988,149,071 | 9,882.42 | 9,881.49 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 462,714,413 | 462,620,686 | 4,627.14 | 4,626.21 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,348,984 | 2,262,167 | 2,348,984 | 2,262,167 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 183,528 | 97,719 | 183,528 | 97,719 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 1,084,349 | 997,718 | 1,084,349 | 997,718 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,915,230 | 1,829,029 | 59,850.94 | 57,157.16 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 482,790 | 396,586 | 482,790 | 396,586 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 372,055 | 285,851 | 372,055 | 285,851 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 178,769 | 93,101 | 178,769 | 93,101 |
| rtree | stable | 100 | len | 1 / call | 1 | 178,775 | 93,107 | 178,775 | 93,107 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,024,209 | 3,937,415 | 40,242.09 | 39,374.15 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,761,696 | 1,674,669 | 55,053 | 52,333.41 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 370,301 | 284,048 | 370,301 | 284,048 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 370,301 | 284,048 | 370,301 | 284,048 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 183,514 | 97,310 | 183,514 | 97,310 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 183,318 | 97,065 | 183,318 | 97,065 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 370,578 | 284,374 | 370,578 | 284,374 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 201,847 | 115,667 | 201,847 | 115,667 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 188,211 | 102,031 | 188,211 | 102,031 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 492,983 | 405,967 | 4,929.83 | 4,059.67 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 444,575 | 357,435 | 4,445.75 | 3,574.35 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 431,084 | 344,068 | 4,310.84 | 3,440.68 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,029,405 | 942,389 | 10,294.05 | 9,423.89 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 418,232 | 331,092 | 4,182.32 | 3,310.92 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 206,745 | 120,565 | 206,745 | 120,565 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 186,925 | 100,745 | 186,925 | 100,745 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 263,252 | 177,206 | 263,252 | 177,206 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 4,124,016 | 4,037,061 | 128,875.50 | 126,158.16 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,135,528 | 1,049,410 | 1,135,528 | 1,049,410 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,130,136 | 1,044,018 | 1,130,136 | 1,044,018 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 178,889 | 93,221 | 178,889 | 93,221 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 178,895 | 93,227 | 178,895 | 93,227 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 956,897,256 | 955,040,096 | 95,689.73 | 95,504.01 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 8,282,748 | 8,189,376 | 258,835.88 | 255,918 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 968,944 | 882,681 | 968,944 | 882,681 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 968,944 | 882,681 | 968,944 | 882,681 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 183,317 | 97,199 | 183,317 | 97,199 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 183,347 | 97,084 | 183,347 | 97,084 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 968,914 | 882,796 | 968,914 | 882,796 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 562,350 | 475,334 | 562,350 | 475,334 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 188,432 | 102,252 | 188,432 | 102,252 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 57,751,290 | 57,657,764 | 5,775.13 | 5,765.78 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 50,718,773 | 50,625,595 | 5,071.88 | 5,062.56 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 50,536,652 | 50,442,996 | 5,053.67 | 5,044.30 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 107,267,994 | 107,174,468 | 10,726.80 | 10,717.45 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 48,544,952 | 48,450,907 | 4,854.50 | 4,845.09 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 738,699 | 651,683 | 738,699 | 651,683 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 186,906 | 100,726 | 186,906 | 100,726 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 600,925 | 514,054 | 600,925 | 514,054 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 4,694,705 | 4,607,636 | 146,709.53 | 143,988.62 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,764,083 | 1,677,965 | 1,764,083 | 1,677,965 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,309,468 | 1,223,350 | 1,309,468 | 1,223,350 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 178,889 | 93,221 | 178,889 | 93,221 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 178,895 | 93,227 | 178,895 | 93,227 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 15,195,487,928 | 15,177,241,780 | 151,954.88 | 151,772.42 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 25,103,166 | 25,008,907 | 784,473.94 | 781,528.34 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,462,803 | 2,375,320 | 2,462,803 | 2,375,320 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,462,803 | 2,375,320 | 2,462,803 | 2,375,320 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 183,492 | 97,374 | 183,492 | 97,374 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 183,743 | 97,480 | 183,743 | 97,480 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,463,055 | 2,375,717 | 2,463,055 | 2,375,717 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 642,107 | 555,091 | 642,107 | 555,091 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 188,552 | 102,372 | 188,552 | 102,372 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 583,402,951 | 583,309,892 | 5,834.03 | 5,833.10 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 512,495,941 | 512,402,556 | 5,124.96 | 5,124.03 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 511,348,911 | 511,255,774 | 5,113.49 | 5,112.56 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 1,051,392,388 | 1,051,299,329 | 10,513.92 | 10,512.99 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 489,241,614 | 489,147,216 | 4,892.42 | 4,891.47 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,832,918 | 1,745,730 | 1,832,918 | 1,745,730 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 187,050 | 100,870 | 187,050 | 100,870 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 786,100 | 699,229 | 786,100 | 699,229 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 113,058 | 27,245 | 113,058 | 27,245 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 165,463 | 79,650 | 1,654.63 | 796.50 |
| set | retained | 100 | any-first | 1 / keys | 1 | 113,040 | 27,227 | 113,040 | 27,227 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 165,443 | 79,630 | 1,654.43 | 796.30 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 2,437,323 | 2,351,549 | 24,373.23 | 23,515.49 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,562,437 | 1,476,663 | 48,826.16 | 46,145.72 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 92,131 | 6,741 | 92,131 | 6,741 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 303,996 | 218,183 | 9,499.88 | 6,818.22 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 392,232 | 306,419 | 12,257.25 | 9,575.59 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,993,527 | 4,905,881 | 49,935.27 | 49,058.81 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,820,487 | 4,734,724 | 48,204.87 | 47,347.24 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,637,865 | 2,550,105 | 26,378.65 | 25,501.05 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,001,069 | 2,915,295 | 30,010.69 | 29,152.95 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,377,304 | 1,291,675 | 43,040.75 | 40,364.84 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,831,135 | 1,745,506 | 57,222.97 | 54,547.06 |
| set | retained | 100 | find-first | 1 / keys | 1 | 113,006 | 27,193 | 113,006 | 27,193 |
| set | retained | 100 | find-last | 100 / keys | 1 | 165,124 | 79,311 | 1,651.24 | 793.11 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 165,212 | 79,399 | 1,652.12 | 793.99 |
| set | retained | 100 | first | 1 / call | 1 | 113,407 | 27,594 | 113,407 | 27,594 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 164,447 | 78,634 | 1,644.47 | 786.34 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 165,138 | 79,325 | 1,651.38 | 793.25 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,809,446 | 4,721,773 | 48,094.46 | 47,217.73 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 303,805 | 217,992 | 9,493.91 | 6,812.25 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 391,625 | 305,812 | 12,238.28 | 9,556.62 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,359,346 | 1,273,603 | 42,479.56 | 39,800.09 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,813,454 | 1,727,711 | 56,670.44 | 53,990.97 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 213,671 | 127,897 | 213,671 | 127,897 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,649,179 | 2,561,419 | 26,491.79 | 25,614.19 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,949,009 | 2,863,235 | 29,490.09 | 28,632.35 |
| set | retained | 100 | is-empty | 1 / call | 1 | 97,848 | 12,402 | 97,848 | 12,402 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 123,820 | 38,007 | 4,952.80 | 1,520.28 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 166,324 | 80,511 | 1,663.24 | 805.11 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 126,948 | 41,135 | 3,967.12 | 1,285.47 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 134,447 | 48,634 | 4,201.47 | 1,519.81 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 173,129 | 87,316 | 1,731.29 | 873.16 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 129,542 | 43,729 | 4,048.19 | 1,366.53 |
| set | retained | 100 | last | 1 / call | 1 | 117,189 | 31,376 | 117,189 | 31,376 |
| set | retained | 100 | len | 1 / call | 1 | 97,857 | 12,411 | 97,857 | 12,411 |
| set | retained | 100 | new-empty | 1 / call | 1 | 261,525 | 174,250 | 261,525 | 174,250 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,333,569 | 2,247,795 | 72,924.03 | 70,243.59 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,336,095 | 2,250,321 | 73,002.97 | 70,322.53 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,548,267 | 4,462,691 | 45,482.67 | 44,626.91 |
| set | retained | 100 | range-empty | 1 / call | 1 | 113,055 | 27,242 | 113,055 | 27,242 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 138,834 | 53,021 | 4,338.56 | 1,656.91 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 144,711 | 58,898 | 4,522.22 | 1,840.56 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 138,409 | 52,596 | 4,325.28 | 1,643.62 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 144,945 | 59,132 | 4,529.53 | 1,847.88 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 93,101 | 7,655 | 93,101 | 7,655 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 708,989 | 623,246 | 22,155.91 | 19,476.44 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,325,877 | 2,240,134 | 72,683.66 | 70,004.19 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,502,000 | 3,416,226 | 35,020 | 34,162.26 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 708,335 | 622,592 | 22,135.47 | 19,456 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,334,273 | 2,248,530 | 72,946.03 | 70,266.56 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,377,140 | 1,291,511 | 43,035.62 | 40,359.72 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,830,971 | 1,745,342 | 57,217.84 | 54,541.94 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 242,400 | 156,587 | 2,424 | 1,565.87 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 126,145 | 40,332 | 3,942.03 | 1,260.38 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 128,605 | 42,792 | 4,018.91 | 1,337.25 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,449,034 | 7,361,274 | 74,490.34 | 73,612.74 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,292,779 | 9,121,231 | 46,463.89 | 45,606.15 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 194,079 | 108,266 | 194,079 | 108,266 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,695,303 | 6,609,490 | 669.53 | 660.95 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 194,061 | 108,248 | 194,061 | 108,248 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,695,283 | 6,609,470 | 669.53 | 660.95 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 400,614,853 | 399,757,124 | 40,061.49 | 39,975.71 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,621,929 | 1,536,155 | 50,685.28 | 48,004.84 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 92,251 | 6,861 | 92,251 | 6,861 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 502,657 | 416,962 | 15,708.03 | 13,030.06 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 780,051 | 694,356 | 24,376.59 | 21,698.62 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 503,977,094 | 503,889,421 | 50,397.71 | 50,388.94 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 509,424,584 | 508,566,855 | 50,942.46 | 50,856.69 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 257,276,547 | 257,188,787 | 25,727.65 | 25,718.88 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 324,654,813 | 323,797,073 | 32,465.48 | 32,379.71 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,693,181 | 1,607,407 | 52,911.91 | 50,231.47 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,279,307 | 2,193,533 | 71,228.34 | 68,547.91 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 194,027 | 108,214 | 194,027 | 108,214 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,675,164 | 6,589,351 | 667.52 | 658.94 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,675,252 | 6,589,439 | 667.53 | 658.94 |
| set | retained | 10,000 | first | 1 / call | 1 | 194,428 | 108,615 | 194,428 | 108,615 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,664,467 | 6,578,654 | 666.45 | 657.87 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,724,558 | 6,638,745 | 672.46 | 663.87 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 495,402,450 | 495,314,777 | 49,540.25 | 49,531.48 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 502,850 | 417,155 | 15,714.06 | 13,036.09 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 779,828 | 694,133 | 24,369.62 | 21,691.66 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,696,760 | 1,611,131 | 53,023.75 | 50,347.84 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,268,046 | 2,182,417 | 70,876.44 | 68,200.53 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 547,012 | 461,238 | 547,012 | 461,238 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 257,191,994 | 257,104,234 | 25,719.20 | 25,710.42 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 327,243,165 | 326,385,425 | 32,724.32 | 32,638.54 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 97,968 | 12,522 | 97,968 | 12,522 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 459,385 | 373,572 | 14,355.78 | 11,674.12 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,785,144 | 6,699,331 | 678.51 | 669.93 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 288,268 | 202,455 | 9,008.38 | 6,326.72 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 489,430 | 403,617 | 15,294.69 | 12,613.03 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,111,772 | 7,025,959 | 711.18 | 702.60 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 480,477 | 394,664 | 15,014.91 | 12,333.25 |
| set | retained | 10,000 | last | 1 / call | 1 | 384,892 | 299,079 | 384,892 | 299,079 |
| set | retained | 10,000 | len | 1 / call | 1 | 97,977 | 12,531 | 97,977 | 12,531 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 261,525 | 174,250 | 261,525 | 174,250 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,586,088 | 2,500,314 | 80,815.25 | 78,134.81 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,671,031 | 2,585,257 | 83,469.72 | 80,789.28 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 494,634,477 | 492,920,439 | 49,463.45 | 49,292.04 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 358,975 | 273,162 | 358,975 | 273,162 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 459,100 | 373,287 | 14,346.88 | 11,665.22 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 484,573 | 398,792 | 15,142.91 | 12,462.25 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 458,255 | 372,474 | 14,320.47 | 11,639.81 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 483,916 | 398,135 | 15,122.38 | 12,441.72 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 93,101 | 7,655 | 93,101 | 7,655 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,243,514 | 1,157,885 | 38,859.81 | 36,183.91 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,586,572 | 2,500,943 | 80,830.38 | 78,154.47 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 450,450,634 | 449,592,905 | 45,045.06 | 44,959.29 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,242,892 | 1,157,263 | 38,840.38 | 36,164.47 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,594,928 | 2,509,299 | 81,091.50 | 78,415.59 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,733,232 | 1,647,458 | 54,163.50 | 51,483.06 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,289,250 | 2,203,476 | 71,539.06 | 68,858.62 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,414,920 | 14,329,107 | 1,441.49 | 1,432.91 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 287,465 | 201,652 | 8,983.28 | 6,301.62 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 479,318 | 393,505 | 14,978.69 | 12,297.03 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 763,104,161 | 763,016,401 | 76,310.42 | 76,301.64 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 952,839,512 | 951,124,032 | 47,641.98 | 47,556.20 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 197,276 | 111,463 | 197,276 | 111,463 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,578,887 | 65,493,074 | 655.79 | 654.93 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 197,258 | 111,445 | 197,258 | 111,445 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,578,867 | 65,493,054 | 655.79 | 654.93 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 4,671,236,131 | 4,662,830,290 | 46,712.36 | 46,628.30 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,727,543 | 1,641,769 | 53,985.72 | 51,305.28 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 92,251 | 6,861 | 92,251 | 6,861 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 547,599 | 461,904 | 17,112.47 | 14,434.50 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 773,619 | 687,924 | 24,175.59 | 21,497.62 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,159,879,543 | 5,159,791,887 | 51,598.80 | 51,597.92 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,361,515,687 | 5,353,109,846 | 53,615.16 | 53,531.10 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,608,384,730 | 2,608,296,970 | 26,083.85 | 26,082.97 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,519,273,545 | 3,510,867,693 | 35,192.74 | 35,108.68 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,090,076 | 2,004,302 | 65,314.88 | 62,634.44 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,442,482 | 2,356,708 | 76,327.56 | 73,647.12 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 197,224 | 111,411 | 197,224 | 111,411 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,378,748 | 65,292,935 | 653.79 | 652.93 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,378,836 | 65,293,023 | 653.79 | 652.93 |
| set | retained | 100,000 | first | 1 / call | 1 | 197,625 | 111,812 | 197,625 | 111,812 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,278,051 | 65,192,238 | 652.78 | 651.92 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,878,142 | 65,792,329 | 658.78 | 657.92 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,998,512,803 | 4,998,425,130 | 49,985.13 | 49,984.25 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 547,792 | 462,097 | 17,118.50 | 14,440.53 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 773,396 | 687,701 | 24,168.62 | 21,490.66 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,095,245 | 2,009,616 | 65,476.41 | 62,800.50 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,434,042 | 2,348,413 | 76,063.81 | 73,387.91 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 545,974 | 460,200 | 545,974 | 460,200 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,607,984,464 | 2,607,896,704 | 26,079.84 | 26,078.97 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,557,858,893 | 3,549,453,041 | 35,578.59 | 35,494.53 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 97,968 | 12,522 | 97,968 | 12,522 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 535,866 | 450,053 | 16,745.81 | 14,064.16 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,478,728 | 66,392,915 | 664.79 | 663.93 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 371,884 | 286,071 | 11,621.38 | 8,939.72 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 501,137 | 415,324 | 15,660.53 | 12,978.88 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,736,226 | 69,650,413 | 697.36 | 696.50 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 504,060 | 418,247 | 15,751.88 | 13,070.22 |
| set | retained | 100,000 | last | 1 / call | 1 | 405,062 | 319,249 | 405,062 | 319,249 |
| set | retained | 100,000 | len | 1 / call | 1 | 97,977 | 12,531 | 97,977 | 12,531 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 261,525 | 174,250 | 261,525 | 174,250 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,790,845 | 2,705,071 | 87,213.91 | 84,533.47 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,295,275 | 3,209,501 | 102,977.34 | 100,296.91 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,058,995,120 | 6,042,196,308 | 60,589.95 | 60,421.96 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 358,643 | 272,830 | 358,643 | 272,830 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 542,861 | 457,048 | 16,964.41 | 14,282.75 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 589,269 | 503,473 | 18,414.66 | 15,733.53 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 542,082 | 456,286 | 16,940.06 | 14,258.94 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 588,768 | 502,987 | 18,399 | 15,718.34 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 93,101 | 7,655 | 93,101 | 7,655 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,222,810 | 1,137,181 | 38,212.81 | 35,536.91 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,795,840 | 2,710,211 | 87,370 | 84,694.09 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,125,126,994 | 5,116,721,153 | 51,251.27 | 51,167.21 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,222,188 | 1,136,559 | 38,193.38 | 35,517.47 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,804,192 | 2,718,563 | 87,631 | 84,955.09 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,133,519 | 2,047,745 | 66,672.47 | 63,992.03 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,458,041 | 2,372,267 | 76,813.78 | 74,133.34 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,778,504 | 142,692,691 | 1,427.79 | 1,426.93 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 371,081 | 285,268 | 11,596.28 | 8,914.62 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 502,901 | 417,088 | 15,715.66 | 13,034 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,711,683,127 | 7,711,595,367 | 77,116.83 | 77,115.95 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,817,223,231 | 9,800,411,527 | 49,086.12 | 49,002.06 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 202,861 | 116,946 | 202,861 | 116,946 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 258,402 | 172,487 | 2,584.02 | 1,724.87 |
| set | stable | 100 | any-first | 1 / keys | 1 | 202,843 | 116,928 | 202,843 | 116,928 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 258,382 | 172,467 | 2,583.82 | 1,724.67 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,870,063 | 2,783,950 | 28,700.63 | 27,839.50 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,910,427 | 1,824,314 | 59,700.84 | 57,009.81 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 173,074 | 87,462 | 173,074 | 87,462 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 606,315 | 520,400 | 18,947.34 | 16,262.50 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 694,551 | 608,636 | 21,704.72 | 19,019.88 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,469,229 | 5,381,222 | 54,692.29 | 53,812.22 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,307,139 | 5,221,026 | 53,071.39 | 52,210.26 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,951,000 | 2,862,879 | 29,510 | 28,628.79 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,018,557 | 3,932,444 | 40,185.57 | 39,324.44 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,762,836 | 1,676,857 | 55,088.62 | 52,401.78 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,054,724 | 1,968,745 | 64,210.12 | 61,523.28 |
| set | stable | 100 | find-first | 1 / keys | 1 | 202,809 | 116,894 | 202,809 | 116,894 |
| set | stable | 100 | find-last | 100 / keys | 1 | 258,063 | 172,148 | 2,580.63 | 1,721.48 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 258,151 | 172,236 | 2,581.51 | 1,722.36 |
| set | stable | 100 | first | 1 / call | 1 | 203,210 | 117,295 | 203,210 | 117,295 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 257,386 | 171,471 | 2,573.86 | 1,714.71 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 258,077 | 172,162 | 2,580.77 | 1,721.62 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,273,882 | 5,185,870 | 52,738.82 | 51,858.70 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 606,124 | 520,209 | 18,941.38 | 16,256.53 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 693,944 | 608,029 | 21,685.75 | 19,000.91 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,744,878 | 1,658,785 | 54,527.44 | 51,837.03 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,037,043 | 1,950,950 | 63,657.59 | 60,967.19 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 383,328 | 297,215 | 383,328 | 297,215 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,962,314 | 2,874,193 | 29,623.14 | 28,741.93 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,966,105 | 3,879,992 | 39,661.05 | 38,799.92 |
| set | stable | 100 | is-empty | 1 / call | 1 | 178,791 | 93,123 | 178,791 | 93,123 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 214,407 | 128,492 | 8,576.28 | 5,139.68 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 259,263 | 173,348 | 2,592.63 | 1,733.48 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 217,535 | 131,620 | 6,797.97 | 4,113.12 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 225,034 | 139,119 | 7,032.31 | 4,347.47 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 266,068 | 180,153 | 2,660.68 | 1,801.53 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 220,129 | 134,214 | 6,879.03 | 4,194.19 |
| set | stable | 100 | last | 1 / call | 1 | 206,992 | 121,077 | 206,992 | 121,077 |
| set | stable | 100 | len | 1 / call | 1 | 178,800 | 93,132 | 178,800 | 93,132 |
| set | stable | 100 | new-empty | 1 / call | 1 | 416,139 | 328,642 | 416,139 | 328,642 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,813,856 | 2,727,743 | 87,933 | 85,241.97 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,814,327 | 2,728,214 | 87,947.72 | 85,256.69 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,183,168 | 5,097,242 | 51,831.68 | 50,972.42 |
| set | stable | 100 | range-empty | 1 / call | 1 | 202,858 | 116,943 | 202,858 | 116,943 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 230,205 | 144,290 | 7,193.91 | 4,509.06 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 236,082 | 150,167 | 7,377.56 | 4,692.72 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 229,780 | 143,865 | 7,180.62 | 4,495.78 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 236,316 | 150,401 | 7,384.88 | 4,700.03 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 174,044 | 88,376 | 174,044 | 88,376 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,017,497 | 931,404 | 31,796.78 | 29,106.38 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,806,186 | 2,720,093 | 87,693.31 | 85,002.91 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,146,788 | 4,060,675 | 41,467.88 | 40,606.75 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,016,843 | 930,750 | 31,776.34 | 29,085.94 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,814,582 | 2,728,489 | 87,955.69 | 85,265.28 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,762,661 | 1,676,682 | 55,083.16 | 52,396.31 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,054,549 | 1,968,570 | 64,204.66 | 61,517.81 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 335,339 | 249,424 | 3,353.39 | 2,494.24 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 216,732 | 130,817 | 6,772.88 | 4,088.03 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 219,192 | 133,277 | 6,849.75 | 4,164.91 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,465,296 | 8,377,175 | 84,652.96 | 83,771.75 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,672,064 | 10,499,838 | 53,360.32 | 52,499.19 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 207,370 | 121,455 | 207,370 | 121,455 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,129,634 | 7,043,719 | 712.96 | 704.37 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 207,352 | 121,437 | 207,352 | 121,437 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,129,614 | 7,043,699 | 712.96 | 704.37 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 460,771,431 | 459,910,301 | 46,077.14 | 45,991.03 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,953,781 | 1,867,668 | 61,055.66 | 58,364.62 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 173,194 | 87,582 | 173,194 | 87,582 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 916,829 | 830,784 | 28,650.91 | 25,962 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,194,223 | 1,108,178 | 37,319.47 | 34,630.56 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 602,056,047 | 601,968,035 | 60,205.60 | 60,196.80 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 606,390,518 | 605,529,388 | 60,639.05 | 60,552.94 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 303,105,596 | 303,017,475 | 30,310.56 | 30,301.75 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 474,457,529 | 473,596,399 | 47,445.75 | 47,359.64 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,190,307 | 2,104,194 | 68,447.09 | 65,756.06 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 2,778,722 | 2,692,609 | 86,835.06 | 84,144.03 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 207,318 | 121,403 | 207,318 | 121,403 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,109,495 | 7,023,580 | 710.95 | 702.36 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,109,583 | 7,023,668 | 710.96 | 702.37 |
| set | stable | 10,000 | first | 1 / call | 1 | 207,719 | 121,804 | 207,719 | 121,804 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,098,798 | 7,012,883 | 709.88 | 701.29 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,158,889 | 7,072,974 | 715.89 | 707.30 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 593,034,086 | 592,946,074 | 59,303.41 | 59,294.61 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 917,022 | 830,977 | 28,656.94 | 25,968.03 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,194,000 | 1,107,955 | 37,312.50 | 34,623.59 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,193,897 | 2,107,918 | 68,559.28 | 65,872.44 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 2,767,472 | 2,681,493 | 86,483.50 | 83,796.66 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 480,157 | 394,044 | 480,157 | 394,044 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 303,018,819 | 302,930,698 | 30,301.88 | 30,293.07 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 477,051,738 | 476,190,608 | 47,705.17 | 47,619.06 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 178,911 | 93,243 | 178,911 | 93,243 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 234,244 | 148,329 | 7,320.12 | 4,635.28 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,219,475 | 7,133,560 | 721.95 | 713.36 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 222,343 | 136,428 | 6,948.22 | 4,263.38 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 264,289 | 178,374 | 8,259.03 | 5,574.19 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,571,439 | 7,485,524 | 757.14 | 748.55 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 254,552 | 168,637 | 7,954.75 | 5,269.91 |
| set | stable | 10,000 | last | 1 / call | 1 | 238,183 | 152,268 | 238,183 | 152,268 |
| set | stable | 10,000 | len | 1 / call | 1 | 178,920 | 93,252 | 178,920 | 93,252 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 416,360 | 328,762 | 416,360 | 328,762 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,147,862 | 3,061,749 | 98,370.69 | 95,679.66 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,234,033 | 3,147,920 | 101,063.53 | 98,372.50 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 592,142,078 | 590,423,548 | 59,214.21 | 59,042.35 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 212,266 | 126,351 | 212,266 | 126,351 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 233,959 | 148,044 | 7,311.22 | 4,626.38 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 259,699 | 173,553 | 8,115.59 | 5,423.53 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 233,362 | 147,231 | 7,292.56 | 4,600.97 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 259,042 | 172,896 | 8,095.06 | 5,403 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 174,044 | 88,376 | 174,044 | 88,376 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,663,627 | 1,577,648 | 51,988.34 | 49,301.50 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,148,357 | 3,062,378 | 98,386.16 | 95,699.31 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 527,623,495 | 526,762,365 | 52,762.35 | 52,676.24 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,663,005 | 1,577,026 | 51,968.91 | 49,282.06 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,156,713 | 3,070,734 | 98,647.28 | 95,960.44 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,230,358 | 2,144,245 | 69,698.69 | 67,007.66 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,788,665 | 2,702,552 | 87,145.78 | 84,454.75 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,849,251 | 14,763,336 | 1,484.93 | 1,476.33 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 221,540 | 135,625 | 6,923.12 | 4,238.28 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 253,393 | 167,478 | 7,918.53 | 5,233.69 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 914,223,823 | 914,135,702 | 91,422.38 | 91,413.57 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,156,042,810 | 1,154,320,550 | 57,802.14 | 57,716.03 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 210,567 | 124,652 | 210,567 | 124,652 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,148,434 | 69,062,519 | 691.48 | 690.63 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 210,549 | 124,634 | 210,549 | 124,634 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,148,414 | 69,062,499 | 691.48 | 690.62 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 5,288,007,768 | 5,279,568,694 | 52,880.08 | 52,795.69 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 2,024,746 | 1,938,633 | 63,273.31 | 60,582.28 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 173,194 | 87,582 | 173,194 | 87,582 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,041,771 | 955,726 | 32,555.34 | 29,866.44 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,187,791 | 1,101,746 | 37,118.47 | 34,429.56 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,206,829,416 | 6,206,741,399 | 62,068.29 | 62,067.41 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,152,362,405 | 6,143,923,331 | 61,523.62 | 61,439.23 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,132,412,708 | 3,132,324,587 | 31,324.13 | 31,323.25 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,837,347,918 | 4,828,908,844 | 48,373.48 | 48,289.09 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,587,202 | 2,501,089 | 80,850.06 | 78,159.03 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,941,897 | 2,855,784 | 91,934.28 | 89,243.25 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 210,515 | 124,600 | 210,515 | 124,600 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,948,295 | 68,862,380 | 689.48 | 688.62 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,948,383 | 68,862,468 | 689.48 | 688.62 |
| set | stable | 100,000 | first | 1 / call | 1 | 210,916 | 125,001 | 210,916 | 125,001 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,847,598 | 68,761,683 | 688.48 | 687.62 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,447,689 | 69,361,774 | 694.48 | 693.62 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,041,302,383 | 6,041,214,371 | 60,413.02 | 60,412.14 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,041,964 | 955,919 | 32,561.38 | 29,872.47 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,187,568 | 1,101,523 | 37,111.50 | 34,422.59 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,592,382 | 2,506,403 | 81,011.94 | 78,325.09 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,933,468 | 2,847,489 | 91,670.88 | 88,984.03 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 479,119 | 393,006 | 479,119 | 393,006 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,132,043,748 | 3,131,955,627 | 31,320.44 | 31,319.56 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,875,787,831 | 4,867,348,757 | 48,757.88 | 48,673.49 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 178,911 | 93,243 | 178,911 | 93,243 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 230,725 | 144,810 | 7,210.16 | 4,525.31 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,048,275 | 69,962,360 | 700.48 | 699.62 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 225,959 | 140,044 | 7,061.22 | 4,376.38 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 275,206 | 189,173 | 8,600.19 | 5,911.66 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,578,118 | 73,492,085 | 735.78 | 734.92 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 278,118 | 192,085 | 8,691.19 | 6,002.66 |
| set | stable | 100,000 | last | 1 / call | 1 | 258,347 | 172,314 | 258,347 | 172,314 |
| set | stable | 100,000 | len | 1 / call | 1 | 178,920 | 93,252 | 178,920 | 93,252 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 416,360 | 328,762 | 416,360 | 328,762 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,338,872 | 3,252,759 | 104,339.75 | 101,648.72 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,887,984 | 3,801,871 | 121,499.50 | 118,808.47 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,129,006,609 | 7,112,164,585 | 71,290.07 | 71,121.65 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 211,934 | 126,019 | 211,934 | 126,019 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 237,720 | 151,805 | 7,428.75 | 4,743.91 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 285,597 | 199,682 | 8,924.91 | 6,240.06 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 237,189 | 151,043 | 7,412.16 | 4,720.09 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 285,146 | 199,231 | 8,910.81 | 6,225.97 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 174,044 | 88,376 | 174,044 | 88,376 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,642,923 | 1,556,944 | 51,341.34 | 48,654.50 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,343,878 | 3,257,899 | 104,496.19 | 101,809.34 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,907,750,469 | 5,899,311,395 | 59,077.50 | 58,993.11 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,642,301 | 1,556,322 | 51,321.91 | 48,635.06 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,352,230 | 3,266,251 | 104,757.19 | 102,070.34 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,630,645 | 2,544,532 | 82,207.66 | 79,516.62 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,957,456 | 2,871,343 | 92,420.50 | 89,729.47 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,348,051 | 146,262,136 | 1,463.48 | 1,462.62 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 225,156 | 139,241 | 7,036.12 | 4,351.28 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 276,959 | 190,926 | 8,654.97 | 5,966.44 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 9,340,325,421 | 9,340,237,300 | 93,403.25 | 93,402.37 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,717,536,591 | 11,700,658,443 | 58,587.68 | 58,503.29 |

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
- Runner: `06b794baaa7ce7d483d7ef07a037172d38a571f8eb2fcedf707dcc11e6afa26e`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Input JSON SHA-256: `3728d40d1ebe26763e3862278e0d406470abe1530689836ec342c056bed256bc`; generator SHA-256: `a8358ec442cc0afec0ef60f6ded430483898620cda3d202ea96ea9000401b0f4`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,034,081 | `6d312fc5cf3c779d5c8ae6cb81ae028d0c0976e0646dc2f98bfec908961ca7e8` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,034,126 | `690c7f9a4e5fc718d2abfdc5b4a0977301060cb18bf0986f83359626fa7ba2e6` |
| [blob-retained](artifacts/blob-retained.wasm) | 986,541 | `c08396430ccc929202474edac5b68ea533321e7cfe099a811e0e437d163ae7b5` |
| [blob-stable](artifacts/blob-stable.wasm) | 986,565 | `fa7b5ed862f09efe2ddbbc835825b894b779e861e6cfa230cdfde8fa14013f6f` |
| [cell-retained](artifacts/cell-retained.wasm) | 986,037 | `a32640e0c552fdc1b253e100111564465d0a1f6e9f63fe2e46fe2ad33708c0b0` |
| [cell-stable](artifacts/cell-stable.wasm) | 986,082 | `fe75c30bb2caad1d3527a32f6f2561793610ff0163b2218bdabb91ee1eaeb65e` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,033,872 | `c7e47dcf6dec1d21045ec68785a4a75b3412af2559698f1a5287db3743ef5622` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,033,917 | `9dbcf3918bb637047bc65b501d4a1ce5521faabd7f04b535a4487b59140ccb94` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,030,580 | `1705b369df57af6b88775148ac0f9b155e4e0a365bbbbd18f1ffe9f6079f54a8` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,030,625 | `ea448cbbd5b9ae2e400bbf5a37478810dfb629f77984567982c5a3ba39c4516e` |
| [map-retained](artifacts/map-retained.wasm) | 1,251,198 | `4ef2b2d9de6ff1871639ec4d5e18f66ca623d0ded118759cdc5ec94d5a83d0d2` |
| [map-stable](artifacts/map-stable.wasm) | 1,250,210 | `cd8cf14d3b36b3bf7d5302ad0c9007d76c4394e69fc604aa3b5546778ffea930` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,090,249 | `6c7e2a0459b626ecacc377f2c601c5d7ec583e5461f81a0d81aa2f2b4f328528` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,090,304 | `9b5f2f86f758f8798b09dea43f26bc4f3ebce9b997d5de21b7d9b0f51c75d38f` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,010,878 | `cc1143c34ce6534f6994ec41ac6e002fe6d5f626989412b4b972db0f8330c656` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,010,902 | `d6e59191d3eb4ff2ec76b98dbeb42e5cae90e5f57c964d6a1d4a463bfc427982` |
| [set-retained](artifacts/set-retained.wasm) | 1,175,788 | `e951486615cee5c5352ab91d560441b96310eb863209f2768aa8dbf29592ef49` |
| [set-stable](artifacts/set-stable.wasm) | 1,175,860 | `145b9dde39eddcb040d96eb6c9976fd5d1ba08dbde8ee2dbbe183969e248f082` |
