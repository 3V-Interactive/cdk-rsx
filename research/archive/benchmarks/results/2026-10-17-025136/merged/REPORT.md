# cdk-rsx collection API benchmark — 2026-10-17 02:55:23 UTC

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
| append-log | retained | 100 | populate | 100 / entry | 1 | 661,448 | 576,050 | 6,614.48 | 5,760.50 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 220,644 | 135,126 | 2,206.44 | 1,351.26 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,741 | 103,223 | 5,898.16 | 3,225.72 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 94,941 | 10,051 | 94,941 | 10,051 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 101,889 | 16,999 | 3,184.03 | 531.22 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,452 | 13,562 | 12,306.50 | 1,695.25 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 646,168 | 560,650 | 20,192.75 | 17,520.31 |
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
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 557,417,570 | 540,681,092 | 5,574.18 | 5,406.81 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 361,331 | 275,813 | 1,411.45 | 1,077.39 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 272,144 | 186,626 | 8,504.50 | 5,832.06 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,600 | 10,082 | 95,600 | 10,082 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,871 | 93,353 | 178,871 | 93,353 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 94,941 | 10,051 | 94,941 | 10,051 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,085 | 177,195 | 8,190.16 | 5,537.34 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,452 | 93,562 | 22,306.50 | 11,695.25 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 478,566 | 392,826 | 14,955.19 | 12,275.81 |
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
| append-log | stable | 100 | populate | 100 / entry | 1 | 796,524 | 710,904 | 7,965.24 | 7,109.04 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 377,287 | 291,547 | 3,772.87 | 2,915.47 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,567 | 262,827 | 10,892.72 | 8,213.34 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 95,886 | 10,660 | 95,886 | 10,660 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,402 | 99,182 | 5,762.56 | 3,099.44 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,240 | 94,027 | 22,405 | 11,753.38 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,033 | 554,293 | 20,001.03 | 17,321.66 |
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
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 566,473,577 | 549,693,587 | 5,664.74 | 5,496.94 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 512,169 | 426,429 | 2,000.66 | 1,665.74 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,382 | 345,642 | 13,480.69 | 10,801.31 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 176,543 | 90,803 | 176,543 | 90,803 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,633 | 253,893 | 339,633 | 253,893 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 95,886 | 10,660 | 95,886 | 10,660 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 263,883 | 178,657 | 8,246.34 | 5,583.03 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,355 | 94,243 | 22,419.38 | 11,780.38 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,907 | 97,502 | 182,907 | 97,502 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 392,249 | 306,579 | 24.52 | 19.16 |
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
| blob | retained | 100 | populate | 100 / byte | 1 | 382,169 | 296,654 | 3,821.69 | 2,966.54 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 103,007 | 17,819 | 6,437.94 | 1,113.69 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 95,706 | 10,891 | 95,706 | 10,891 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 103,447 | 18,259 | 1,616.36 | 285.30 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 103,903 | 18,715 | 1,039.03 | 187.15 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 103,385 | 18,197 | 2,067.70 | 363.94 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 96,375 | 11,560 | 96,375 | 11,560 |
| blob | retained | 100 | stats | 1 / call | 1 | 95,234 | 10,419 | 95,234 | 10,419 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,422 | 257,753 | 343,422 | 257,753 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 392,268 | 306,599 | 24.52 | 19.16 |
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
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,195,928 | 2,595,506 | 31.96 | 25.96 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,609 | 105,166 | 1,489.13 | 821.61 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 96,194 | 11,125 | 96,194 | 11,125 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 103,925 | 18,482 | 1,623.83 | 288.78 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,781,632 | 1,696,189 | 17.82 | 16.96 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 184,675 | 99,232 | 1,442.77 | 775.25 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 96,875 | 11,806 | 96,875 | 11,806 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 95,708 | 10,639 | 95,708 | 10,639 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,494 | 257,753 | 343,494 | 257,753 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,533 | 465,641 | 34.47 | 29.10 |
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
| blob | stable | 100 | populate | 100 / byte | 1 | 375,907 | 289,928 | 3,759.07 | 2,899.28 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,250 | 97,732 | 11,453.12 | 6,108.25 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 96,741 | 11,590 | 96,741 | 11,590 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 183,921 | 98,397 | 2,873.77 | 1,537.45 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 184,371 | 98,739 | 1,843.71 | 987.39 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 183,628 | 98,110 | 3,672.56 | 1,962.20 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 97,410 | 12,259 | 97,410 | 12,259 |
| blob | stable | 100 | stats | 1 / call | 1 | 96,269 | 11,118 | 96,269 | 11,118 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,784 | 337,893 | 423,784 | 337,893 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,704 | 628,813 | 44.67 | 39.30 |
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
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,973,732 | 3,371,414 | 39.74 | 33.71 |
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
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 258,101 | 170,826 | 258,101 | 170,826 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 656,711 | 570,968 | 6,567.11 | 5,709.68 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 258,198 | 170,923 | 258,198 | 170,923 |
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
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 250,477 | 163,202 | 250,477 | 163,202 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 605,138,745 | 588,332,186 | 6,051.39 | 5,883.32 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 250,574 | 163,299 | 250,574 | 163,299 |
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
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 409,670 | 322,173 | 409,670 | 322,173 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 791,020 | 704,941 | 7,910.20 | 7,049.41 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 409,767 | 322,270 | 409,767 | 322,270 |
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
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 409,670 | 322,173 | 409,670 | 322,173 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 601,223,012 | 584,372,599 | 6,012.23 | 5,843.73 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 409,767 | 322,270 | 409,767 | 322,270 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,674 | 98,861 | 1,846.74 | 988.61 |
| cell | retained | 100 | get | 100 / byte | 1 | 99,938 | 14,678 | 999.38 | 146.78 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,899 | 101,378 | 186,899 | 101,378 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 203,619 | 117,816 | 203,619 | 117,816 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 185,001 | 99,198 | 185,001 | 99,198 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 183,435 | 97,985 | 183,435 | 97,985 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 199,939 | 114,136 | 199,939 | 114,136 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 181,196 | 95,406 | 181,196 | 95,406 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,826 | 96,013 | 181,826 | 96,013 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,307,486 | 2,221,673 | 23.07 | 22.22 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,418,572 | 1,333,312 | 14.19 | 13.33 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,223,175 | 1,137,654 | 1,223,175 | 1,137,654 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,604,184 | 2,518,106 | 2,604,184 | 2,518,106 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,603,260 | 2,517,182 | 2,603,260 | 2,517,182 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 343,435 | 257,985 | 343,435 | 257,985 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,281,511 | 1,195,433 | 1,281,511 | 1,195,433 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,587 | 1,194,509 | 1,280,587 | 1,194,509 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 971,319 | 885,241 | 971,319 | 885,241 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,802 | 260,666 | 3,468.02 | 2,606.66 |
| cell | stable | 100 | get | 100 / byte | 1 | 181,694 | 96,098 | 1,816.94 | 960.98 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,665 | 262,808 | 348,665 | 262,808 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 366,346 | 280,327 | 366,346 | 280,327 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,358 | 261,219 | 347,358 | 261,219 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 346,107 | 260,435 | 346,107 | 260,435 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 361,009 | 274,984 | 361,009 | 274,984 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,884 | 255,872 | 341,884 | 255,872 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,514 | 256,479 | 342,514 | 256,479 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,909,468 | 2,823,305 | 29.09 | 28.23 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,020,643 | 1,935,033 | 20.21 | 19.35 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,875 | 1,295,018 | 1,380,875 | 1,295,018 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,046,122 | 2,959,854 | 3,046,122 | 2,959,854 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,045,198 | 2,958,930 | 3,045,198 | 2,958,930 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 503,809 | 418,137 | 503,809 | 418,137 |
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
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,557 | 229,086 | 9,829.91 | 7,158.94 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,720 | 93,249 | 178,720 | 93,249 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,651 | 238,180 | 10,114.09 | 7,443.12 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100 | populate | 100 / entry | 1 | 641,971 | 556,755 | 6,419.71 | 5,567.55 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,889 | 232,418 | 9,934.03 | 7,263.06 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 178,401 | 92,930 | 178,401 | 92,930 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 332,275 | 246,804 | 10,383.59 | 7,712.62 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,480 | 17,590 | 3,202.50 | 549.69 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,044 | 14,154 | 12,380.50 | 1,769.25 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 220,831 | 135,360 | 2,208.31 | 1,353.60 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,698 | 103,227 | 5,896.81 | 3,225.84 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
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
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,822 | 551,351 | 19,900.69 | 17,229.72 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,840 | 173,369 | 258,840 | 173,369 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 407,265 | 321,794 | 12,727.03 | 10,056.06 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 542,849,542 | 526,123,404 | 5,428.50 | 5,261.23 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 638,695 | 553,224 | 19,959.22 | 17,288.25 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 338,401 | 252,930 | 338,401 | 252,930 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 573,081 | 487,610 | 17,908.78 | 15,237.81 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,677 | 177,787 | 8,208.66 | 5,555.84 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,044 | 94,154 | 22,380.50 | 11,769.25 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 362,198 | 276,727 | 1,414.84 | 1,080.96 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 272,101 | 186,630 | 8,503.16 | 5,832.19 |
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
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,983 | 389,290 | 14,843.22 | 12,165.31 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,679 | 173,986 | 259,679 | 173,986 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 481,194 | 395,501 | 15,037.31 | 12,359.41 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100 | populate | 100 / entry | 1 | 777,003 | 691,565 | 7,770.03 | 6,915.65 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,930 | 386,237 | 14,747.81 | 12,069.91 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 339,163 | 253,470 | 339,163 | 253,470 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,433 | 397,740 | 15,107.28 | 12,429.38 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,993 | 99,773 | 5,781.03 | 3,117.91 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,832 | 94,619 | 22,479 | 11,827.38 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 377,474 | 291,781 | 3,774.74 | 2,917.81 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,524 | 262,831 | 10,891.38 | 8,213.47 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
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
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 716,984 | 631,291 | 22,405.75 | 19,727.84 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,799 | 174,106 | 259,799 | 174,106 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,220 | 478,527 | 17,631.88 | 14,953.97 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 551,905,490 | 535,135,840 | 5,519.05 | 5,351.36 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,560 | 546,867 | 19,767.50 | 17,089.59 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 419,163 | 333,470 | 419,163 | 333,470 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 644,063 | 558,370 | 20,126.97 | 17,449.06 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,475 | 179,249 | 8,264.84 | 5,601.53 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,947 | 94,835 | 22,493.38 | 11,854.38 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 513,036 | 427,343 | 2,004.05 | 1,669.31 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,339 | 345,646 | 13,479.34 | 10,801.44 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 110,490 | 25,216 | 110,490 | 25,216 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 385,185 | 299,911 | 385,185 | 299,911 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 385,237 | 299,963 | 385,237 | 299,963 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 122,612 | 37,338 | 122,612 | 37,338 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,959,140 | 2,873,366 | 29,591.40 | 28,733.66 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,103,106 | 1,017,332 | 34,472.06 | 31,791.62 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 103,546 | 18,272 | 103,546 | 18,272 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 102,319 | 17,045 | 102,319 | 17,045 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 346,735 | 261,461 | 3,467.35 | 2,614.61 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 385,833 | 300,559 | 3,858.33 | 3,005.59 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,379 | 103,605 | 189,379 | 103,605 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,400 | 16,626 | 102,400 | 16,626 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 644,280 | 558,651 | 20,133.75 | 17,457.84 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 123,818 | 38,544 | 123,818 | 38,544 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 384,562 | 299,288 | 384,562 | 299,288 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 394,104 | 308,830 | 3,941.04 | 3,088.30 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 386,858 | 301,584 | 3,868.58 | 3,015.84 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 333,943 | 248,700 | 10,435.72 | 7,771.88 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 103,969 | 18,695 | 103,969 | 18,695 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 104,978 | 19,704 | 104,978 | 19,704 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 102,887 | 17,613 | 102,887 | 17,613 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 293,628 | 208,385 | 9,175.88 | 6,512.03 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 102,558 | 17,284 | 102,558 | 17,284 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 188,128 | 102,354 | 188,128 | 102,354 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 752,188 | 666,445 | 23,505.88 | 20,826.41 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,680 | 112,906 | 198,680 | 112,906 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,541 | 113,767 | 199,541 | 113,767 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,265 | 10,375 | 95,265 | 10,375 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 386,625 | 301,351 | 3,866.25 | 3,013.51 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 220,249 | 134,876 | 6,882.78 | 4,214.88 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 347,445 | 262,171 | 3,474.45 | 2,621.71 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 346,557 | 261,283 | 3,465.57 | 2,612.83 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,272 | 10,382 | 95,272 | 10,382 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,995 | 160,720 | 247,995 | 160,720 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,115,342 | 2,029,151 | 21,153.42 | 20,291.51 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,414 | 101,640 | 187,414 | 101,640 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 197,966 | 112,192 | 197,966 | 112,192 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,310 | 105,536 | 191,310 | 105,536 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,263 | 16,489 | 102,263 | 16,489 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 189,389 | 103,615 | 189,389 | 103,615 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,434 | 16,660 | 102,434 | 16,660 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,495 | 102,721 | 188,495 | 102,721 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 198,671 | 112,897 | 198,671 | 112,897 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,647 | 105,873 | 191,647 | 105,873 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,219 | 16,445 | 102,219 | 16,445 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 644,056 | 558,427 | 20,126.75 | 17,450.84 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 386,428 | 301,154 | 3,864.28 | 3,011.54 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 346,227 | 260,953 | 3,462.27 | 2,609.53 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 189,015 | 103,241 | 189,015 | 103,241 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 199,176 | 113,402 | 199,176 | 113,402 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 386,243 | 300,969 | 3,862.43 | 3,009.69 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 385,218 | 299,944 | 3,852.18 | 2,999.44 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 440,904 | 355,630 | 440,904 | 355,630 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 397,783,170 | 397,697,896 | 397,783,170 | 397,697,896 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 397,883,122 | 397,797,848 | 397,883,122 | 397,797,848 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 126,483,790 | 126,398,516 | 126,483,790 | 126,398,516 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,091,309,709 | 11,082,903,868 | 110,913.10 | 110,829.04 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,822,066 | 6,736,292 | 213,189.56 | 210,509.12 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 428,477 | 343,203 | 428,477 | 343,203 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 347,701 | 262,427 | 347,701 | 262,427 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 361,182,116 | 361,096,842 | 3,611.82 | 3,610.97 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 400,282,114 | 400,196,840 | 4,002.82 | 4,001.97 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,550 | 508,776 | 594,550 | 508,776 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,795 | 262,021 | 347,795 | 262,021 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,498,986 | 8,412,854 | 265,593.31 | 262,901.69 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 126,459,841 | 126,374,567 | 126,459,841 | 126,374,567 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 397,782,427 | 397,697,153 | 397,782,427 | 397,697,153 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 407,382,369 | 407,297,095 | 4,073.82 | 4,072.97 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 400,082,423 | 399,997,149 | 4,000.82 | 3,999.97 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,896,306 | 6,811,177 | 215,509.56 | 212,849.28 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 429,121 | 343,847 | 429,121 | 343,847 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 429,811 | 344,537 | 429,811 | 344,537 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 348,282 | 263,008 | 348,282 | 263,008 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,357,637 | 4,272,508 | 136,176.16 | 133,515.88 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 347,940 | 262,666 | 347,940 | 262,666 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,299 | 507,525 | 593,299 | 507,525 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,570,134 | 7,484,148 | 236,566.69 | 233,879.62 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 684,337 | 598,563 | 684,337 | 598,563 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 836,335 | 750,103 | 836,335 | 750,103 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,385 | 10,495 | 95,385 | 10,495 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 400,681,590 | 400,596,316 | 4,006.82 | 4,005.96 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,734,080 | 2,648,686 | 85,440 | 82,771.44 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 361,181,910 | 361,096,636 | 3,611.82 | 3,610.97 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 360,682,438 | 360,597,164 | 3,606.82 | 3,605.97 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,392 | 10,502 | 95,392 | 10,502 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,860 | 480,585 | 567,860 | 480,585 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,365,218,451 | 6,348,315,732 | 63,652.18 | 63,483.16 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 592,585 | 506,811 | 592,585 | 506,811 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 683,623 | 597,849 | 683,623 | 597,849 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 677,146 | 591,372 | 677,146 | 591,372 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,658 | 261,884 | 347,658 | 261,884 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 594,560 | 508,786 | 594,560 | 508,786 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,829 | 262,055 | 347,829 | 262,055 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,666 | 507,892 | 593,666 | 507,892 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 684,328 | 598,554 | 684,328 | 598,554 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 677,483 | 591,709 | 677,483 | 591,709 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,614 | 261,840 | 347,614 | 261,840 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,501,579 | 8,415,479 | 265,674.34 | 262,983.72 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 400,481,593 | 400,396,319 | 4,004.82 | 4,003.96 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 360,682,108 | 360,596,834 | 3,606.82 | 3,605.97 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 594,186 | 508,412 | 594,186 | 508,412 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,835 | 599,061 | 684,835 | 599,061 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 400,281,608 | 400,196,334 | 4,002.82 | 4,001.96 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 399,682,099 | 399,596,825 | 3,996.82 | 3,995.97 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 194,497 | 108,887 | 194,497 | 108,887 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 531,945 | 446,335 | 531,945 | 446,335 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 531,997 | 446,387 | 531,997 | 446,387 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 209,469 | 123,859 | 209,469 | 123,859 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,389,374 | 3,303,264 | 33,893.74 | 33,032.64 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,351,458 | 1,265,348 | 42,233.06 | 39,542.12 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 187,098 | 101,602 | 187,098 | 101,602 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 185,735 | 100,239 | 185,735 | 100,239 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 483,066 | 397,456 | 4,830.66 | 3,974.56 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 532,564 | 446,954 | 5,325.64 | 4,469.54 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,089 | 266,979 | 353,089 | 266,979 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,963 | 99,853 | 185,963 | 99,853 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 837,662 | 751,697 | 26,176.94 | 23,490.53 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 210,675 | 125,065 | 210,675 | 125,065 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 531,322 | 445,712 | 531,322 | 445,712 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 540,864 | 455,254 | 5,408.64 | 4,552.54 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 533,618 | 448,008 | 5,336.18 | 4,480.08 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 470,141 | 384,562 | 14,691.91 | 12,017.56 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 187,854 | 102,244 | 187,854 | 102,244 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 188,647 | 103,151 | 188,647 | 103,151 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 186,316 | 100,820 | 186,316 | 100,820 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 405,120 | 319,541 | 12,660 | 9,985.66 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 186,203 | 100,593 | 186,203 | 100,593 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,734 | 265,624 | 351,734 | 265,624 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 918,886 | 832,807 | 28,715.19 | 26,025.22 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 361,162 | 275,052 | 361,162 | 275,052 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 362,074 | 275,964 | 362,074 | 275,964 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,249 | 11,023 | 96,249 | 11,023 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 533,385 | 447,775 | 5,333.85 | 4,477.75 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 323,556 | 237,837 | 10,111.12 | 7,432.41 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 483,805 | 398,195 | 4,838.05 | 3,981.95 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 482,888 | 397,278 | 4,828.88 | 3,972.78 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,256 | 11,030 | 96,256 | 11,030 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 401,466 | 313,969 | 401,466 | 313,969 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,139,462 | 2,052,941 | 21,394.62 | 20,529.41 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 351,020 | 264,910 | 351,020 | 264,910 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 360,448 | 274,338 | 360,448 | 274,338 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,430 | 268,320 | 354,430 | 268,320 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,826 | 99,716 | 185,826 | 99,716 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,099 | 266,989 | 353,099 | 266,989 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,997 | 99,887 | 185,997 | 99,887 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,205 | 266,095 | 352,205 | 266,095 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 361,153 | 275,043 | 361,153 | 275,043 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,871 | 268,761 | 354,871 | 268,761 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,782 | 99,672 | 185,782 | 99,672 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 837,376 | 751,411 | 26,168 | 23,481.59 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 533,188 | 447,578 | 5,331.88 | 4,475.78 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 482,558 | 396,948 | 4,825.58 | 3,969.48 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,725 | 266,615 | 352,725 | 266,615 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,658 | 275,548 | 361,658 | 275,548 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 533,003 | 447,393 | 5,330.03 | 4,473.93 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 531,949 | 446,339 | 5,319.49 | 4,463.39 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 285,136 | 199,640 | 285,136 | 199,640 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 491,576,872 | 491,491,376 | 491,576,872 | 491,491,376 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 491,676,824 | 491,591,328 | 491,676,824 | 491,591,328 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 150,069,656 | 149,984,160 | 150,069,656 | 149,984,160 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,718,060,121 | 11,709,632,544 | 117,180.60 | 117,096.33 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,302,437 | 7,216,441 | 228,201.16 | 225,513.78 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 193,773 | 108,132 | 193,773 | 108,132 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 192,861 | 107,220 | 192,861 | 107,220 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 444,608,683 | 444,523,073 | 4,446.09 | 4,445.23 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 494,108,681 | 494,023,071 | 4,941.09 | 4,940.23 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,092,612 | 6,006,134 | 190,394.12 | 187,691.69 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 150,045,716 | 149,960,220 | 150,045,716 | 149,960,220 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 491,576,363 | 491,490,753 | 491,576,363 | 491,490,753 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 501,176,305 | 501,090,695 | 5,011.76 | 5,010.91 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 493,876,359 | 493,790,749 | 4,938.76 | 4,937.91 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,559,955 | 3,474,480 | 111,248.59 | 108,577.50 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 274,245 | 188,749 | 274,245 | 188,749 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 275,211 | 189,570 | 275,211 | 189,570 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 193,442 | 107,801 | 193,442 | 107,801 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 913,396 | 827,921 | 28,543.62 | 25,872.53 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 192,824 | 107,328 | 192,824 | 107,328 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 438,140 | 352,144 | 438,140 | 352,144 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,742,403 | 6,656,039 | 210,700.09 | 208,001.22 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 768,058 | 682,062 | 768,058 | 682,062 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,072,758 | 986,293 | 1,072,758 | 986,293 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,369 | 11,143 | 96,369 | 11,143 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 494,475,526 | 494,389,916 | 4,944.76 | 4,943.90 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,686,811 | 2,601,195 | 83,962.84 | 81,287.34 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 444,575,846 | 444,490,236 | 4,445.76 | 4,444.90 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 444,109,005 | 444,023,395 | 4,441.09 | 4,440.23 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,376 | 11,150 | 96,376 | 11,150 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 401,466 | 313,969 | 401,466 | 313,969 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,505,172,411 | 6,488,199,098 | 65,051.72 | 64,881.99 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,651 | 351,541 | 437,651 | 351,541 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 767,569 | 681,459 | 767,569 | 681,459 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,181 | 595,185 | 681,181 | 595,185 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,460 | 106,464 | 192,460 | 106,464 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,505 | 353,509 | 439,505 | 353,509 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,631 | 106,635 | 192,631 | 106,635 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,611 | 352,615 | 438,611 | 352,615 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 768,049 | 682,053 | 768,049 | 682,053 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,622 | 595,626 | 681,622 | 595,626 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,416 | 106,420 | 192,416 | 106,420 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,086,863 | 6,000,530 | 190,214.47 | 187,516.56 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 494,275,529 | 494,189,919 | 4,942.76 | 4,941.90 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 444,108,675 | 444,023,065 | 4,441.09 | 4,440.23 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,131 | 353,135 | 439,131 | 353,135 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,556 | 682,560 | 768,556 | 682,560 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 494,075,544 | 493,989,934 | 4,940.76 | 4,939.90 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 493,508,666 | 493,423,056 | 4,935.09 | 4,934.23 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 109,866 | 24,592 | 109,866 | 24,592 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 322,885 | 237,611 | 322,885 | 237,611 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 322,927 | 237,653 | 322,927 | 237,653 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 119,485 | 34,211 | 119,485 | 34,211 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,919,586 | 2,833,812 | 29,195.86 | 28,338.12 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,090,480 | 1,004,706 | 34,077.50 | 31,397.06 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 317,450 | 232,207 | 9,920.31 | 7,256.47 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 103,460 | 18,186 | 103,460 | 18,186 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 293,871 | 208,628 | 9,183.47 | 6,519.62 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 102,572 | 17,298 | 102,572 | 17,298 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 554,691 | 469,062 | 17,334.09 | 14,658.19 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 119,490 | 34,216 | 119,490 | 34,216 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 322,935 | 237,661 | 322,935 | 237,661 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 322,196 | 236,922 | 3,221.96 | 2,369.22 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 323,079 | 237,805 | 3,230.79 | 2,378.05 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 103,849 | 18,575 | 103,849 | 18,575 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 102,586 | 17,312 | 102,586 | 17,312 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 103,179 | 17,405 | 103,179 | 17,405 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 732,106 | 646,363 | 22,878.31 | 20,198.84 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 198,071 | 112,297 | 198,071 | 112,297 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,930 | 113,156 | 198,930 | 113,156 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 323,008 | 237,734 | 3,230.08 | 2,377.34 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 182,474 | 97,221 | 5,702.31 | 3,038.16 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,276 | 10,386 | 95,276 | 10,386 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 248,019 | 160,744 | 248,019 | 160,744 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,057,496 | 1,971,282 | 20,574.96 | 19,712.82 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,042 | 105,268 | 191,042 | 105,268 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,243 | 16,469 | 102,243 | 16,469 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 197,986 | 112,212 | 197,986 | 112,212 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 102,111 | 16,337 | 102,111 | 16,337 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 554,621 | 468,992 | 17,331.91 | 14,656 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 322,018 | 236,744 | 3,220.18 | 2,367.44 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 440,298 | 355,024 | 440,298 | 355,024 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 335,204,476 | 335,119,202 | 335,204,476 | 335,119,202 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 335,304,418 | 335,219,144 | 335,304,418 | 335,219,144 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 110,744,279 | 110,659,005 | 110,744,279 | 110,659,005 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,051,714,217 | 11,043,308,376 | 110,517.14 | 110,433.08 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,809,440 | 6,723,666 | 212,795 | 210,114.56 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,879,813 | 6,794,684 | 214,994.16 | 212,333.88 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 428,612 | 343,338 | 428,612 | 343,338 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,357,880 | 4,272,751 | 136,183.75 | 133,523.47 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 347,954 | 262,680 | 347,954 | 262,680 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,290,744 | 7,204,612 | 227,835.75 | 225,144.12 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 110,744,284 | 110,659,010 | 110,744,284 | 110,659,010 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 335,304,426 | 335,219,152 | 335,304,426 | 335,219,152 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 335,203,667 | 335,118,393 | 3,352.04 | 3,351.18 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 336,003,750 | 335,918,476 | 3,360.04 | 3,359.18 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 429,001 | 343,727 | 429,001 | 343,727 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 347,968 | 262,694 | 347,968 | 262,694 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 428,350 | 342,576 | 428,350 | 342,576 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,549,122 | 7,463,136 | 235,910.06 | 233,223 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,730 | 597,956 | 683,730 | 597,956 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 835,719 | 749,487 | 835,719 | 749,487 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,387 | 10,497 | 95,387 | 10,497 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 336,702,979 | 336,617,705 | 3,367.03 | 3,366.18 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,694,728 | 2,609,454 | 84,210.25 | 81,545.44 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,396 | 10,506 | 95,396 | 10,506 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 567,884 | 480,609 | 567,884 | 480,609 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,307,797,474 | 6,290,912,887 | 63,077.97 | 62,909.13 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,878 | 591,104 | 676,878 | 591,104 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,638 | 261,864 | 347,638 | 261,864 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,461 | 9,571 | 94,461 | 9,571 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 688,993 | 603,219 | 688,993 | 603,219 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,506 | 261,732 | 347,506 | 261,732 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,291,859 | 7,205,759 | 227,870.59 | 225,179.97 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 335,702,989 | 335,617,715 | 3,357.03 | 3,356.18 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 193,769 | 108,159 | 193,769 | 108,159 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 459,245 | 373,635 | 459,245 | 373,635 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 459,287 | 373,677 | 459,287 | 373,677 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 205,822 | 120,212 | 205,822 | 120,212 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,349,820 | 3,263,710 | 33,498.20 | 32,637.10 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,338,832 | 1,252,722 | 41,838.50 | 39,147.56 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 449,328 | 363,749 | 14,041.50 | 11,367.16 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 187,241 | 101,631 | 187,241 | 101,631 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 405,363 | 319,784 | 12,667.59 | 9,993.25 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 186,217 | 100,607 | 186,217 | 100,607 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 749,539 | 663,574 | 23,423.09 | 20,736.69 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 205,827 | 120,217 | 205,827 | 120,217 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 459,295 | 373,685 | 459,295 | 373,685 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 458,556 | 372,946 | 4,585.56 | 3,729.46 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 459,439 | 373,829 | 4,594.39 | 3,738.29 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 187,728 | 102,118 | 187,728 | 102,118 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 186,231 | 100,621 | 186,231 | 100,621 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,878 | 100,768 | 186,878 | 100,768 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 898,804 | 812,725 | 28,087.62 | 25,397.66 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 360,553 | 274,443 | 360,553 | 274,443 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,463 | 275,353 | 361,463 | 275,353 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,251 | 11,025 | 96,251 | 11,025 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 459,368 | 373,758 | 4,593.68 | 3,737.58 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,775 | 196,046 | 8,805.47 | 6,126.44 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,260 | 11,034 | 96,260 | 11,034 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,096,606 | 2,010,168 | 20,966.06 | 20,101.68 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,162 | 268,052 | 354,162 | 268,052 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,806 | 99,696 | 185,806 | 99,696 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 362,788 | 276,678 | 362,788 | 276,678 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 185,674 | 99,564 | 185,674 | 99,564 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 749,429 | 663,464 | 23,419.66 | 20,733.25 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 458,378 | 372,768 | 4,583.78 | 3,727.68 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 284,426 | 198,930 | 284,426 | 198,930 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 418,598,178 | 418,512,682 | 418,598,178 | 418,512,682 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 418,698,120 | 418,612,624 | 418,698,120 | 418,612,624 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 131,714,441 | 131,628,945 | 131,714,441 | 131,628,945 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,678,464,629 | 11,670,037,052 | 116,784.65 | 116,700.37 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,289,811 | 7,203,815 | 227,806.59 | 225,119.22 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 1,139,142 | 1,053,667 | 35,598.19 | 32,927.09 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 193,632 | 108,136 | 193,632 | 108,136 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 913,639 | 828,164 | 28,551.22 | 25,880.12 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 192,838 | 107,342 | 192,838 | 107,342 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,845,858 | 3,759,380 | 120,183.06 | 117,480.62 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 131,714,446 | 131,628,950 | 131,714,446 | 131,628,950 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 418,698,128 | 418,612,632 | 418,698,128 | 418,612,632 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 418,597,603 | 418,511,993 | 4,185.98 | 4,185.12 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 419,397,686 | 419,312,076 | 4,193.98 | 4,193.12 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 194,119 | 108,623 | 194,119 | 108,623 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 192,852 | 107,356 | 192,852 | 107,356 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,288 | 107,292 | 193,288 | 107,292 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,721,391 | 6,635,027 | 210,043.47 | 207,344.59 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,451 | 681,455 | 767,451 | 681,455 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,072,142 | 985,677 | 1,072,142 | 985,677 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,371 | 11,145 | 96,371 | 11,145 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 420,096,915 | 420,011,305 | 4,200.97 | 4,200.11 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,643,230 | 2,557,765 | 82,600.94 | 79,930.16 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,380 | 11,154 | 96,380 | 11,154 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 401,490 | 313,993 | 401,490 | 313,993 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,440,397,691 | 6,423,443,207 | 64,403.98 | 64,234.43 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,913 | 594,917 | 680,913 | 594,917 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,440 | 106,444 | 192,440 | 106,444 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,445 | 10,219 | 95,445 | 10,219 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 856,174 | 770,178 | 856,174 | 770,178 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,308 | 106,312 | 192,308 | 106,312 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,841,987 | 3,755,654 | 120,062.09 | 117,364.19 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 419,096,925 | 419,011,315 | 4,190.97 | 4,190.11 |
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
| history-ring | retained | 100 | populate | 100 / entry | 1 | 589,953 | 504,553 | 5,899.53 | 5,045.53 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 325,571 | 240,043 | 10,174.09 | 7,501.34 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,957 | 93,429 | 178,957 | 93,429 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 96,547 | 11,657 | 96,547 | 11,657 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,490 | 17,600 | 3,202.81 | 550 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,053 | 14,163 | 12,381.62 | 1,770.38 |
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
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 485,760,703 | 469,023,833 | 4,857.61 | 4,690.24 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 650,661 | 565,133 | 20,333.16 | 17,660.41 |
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
| history-ring | stable | 100 | populate | 100 / entry | 1 | 725,029 | 639,407 | 7,250.29 | 6,394.07 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,837 | 390,087 | 14,869.91 | 12,190.22 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,626 | 253,876 | 339,626 | 253,876 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 177,404 | 92,178 | 177,404 | 92,178 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 185,003 | 99,783 | 5,781.34 | 3,118.22 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,841 | 94,628 | 22,480.12 | 11,828.50 |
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
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 494,816,710 | 478,036,328 | 4,948.17 | 4,780.36 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 720,119 | 634,369 | 22,503.72 | 19,824.03 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,626 | 413,876 | 499,626 | 413,876 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 177,404 | 92,178 | 177,404 | 92,178 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,484 | 179,258 | 8,265.12 | 5,601.81 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,956 | 94,844 | 22,494.50 | 11,855.50 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 114,864 | 29,590 | 114,864 | 29,590 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 189,382 | 104,108 | 1,893.82 | 1,041.08 |
| map | retained | 100 | any_first | 1 / entries | 1 | 114,893 | 29,619 | 114,893 | 29,619 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 190,303 | 105,029 | 1,903.03 | 1,050.29 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,357,822 | 2,272,048 | 23,578.22 | 22,720.48 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 662,887 | 577,113 | 20,715.22 | 18,034.78 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 140,760 | 55,486 | 5,630.40 | 2,219.44 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 100,593 | 15,319 | 100,593 | 15,319 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 103,644 | 18,370 | 103,644 | 18,370 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,921,135 | 4,833,462 | 49,211.35 | 48,334.62 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,866,442 | 4,780,668 | 48,664.42 | 47,806.68 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 124,924 | 39,650 | 4,996.96 | 1,586 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 134,643 | 49,369 | 5,385.72 | 1,974.76 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 212,211 | 126,437 | 212,211 | 126,437 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 115,181 | 29,407 | 115,181 | 29,407 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,103 | 1,278,329 | 42,628.22 | 39,947.78 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,388 | 1,286,614 | 42,887.12 | 40,206.69 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,679,541 | 1,593,767 | 52,485.66 | 49,805.22 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,583,451 | 2,495,778 | 25,834.51 | 24,957.78 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,529,715 | 2,443,941 | 25,297.15 | 24,439.41 |
| map | retained | 100 | find_first | 1 / entries | 1 | 114,883 | 29,609 | 114,883 | 29,609 |
| map | retained | 100 | find_last | 100 / entries | 1 | 190,039 | 104,765 | 1,900.39 | 1,047.65 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 149,952 | 64,678 | 2,940.24 | 1,268.20 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 190,186 | 104,912 | 1,901.86 | 1,049.12 |
| map | retained | 100 | first | 1 / calls | 1 | 115,383 | 30,109 | 115,383 | 30,109 |
| map | retained | 100 | fold | 100 / entries | 1 | 198,210 | 112,936 | 1,982.10 | 1,129.36 |
| map | retained | 100 | for_each | 100 / entries | 1 | 190,370 | 105,096 | 1,903.70 | 1,050.96 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,754,553 | 4,666,893 | 47,545.53 | 46,668.93 |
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
| map | retained | 100 | new | 1 / calls | 1 | 244,865 | 157,603 | 244,865 | 157,603 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,816 | 132,042 | 217,816 | 132,042 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,710 | 124,936 | 210,710 | 124,936 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,748,896 | 4,663,450 | 47,488.96 | 46,634.50 |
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
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,195,143 | 4,109,369 | 41,951.43 | 41,093.69 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 974,287 | 888,513 | 30,446.47 | 27,766.03 |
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
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,679,325 | 1,593,551 | 52,478.91 | 49,798.47 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 290,276 | 205,002 | 2,902.76 | 2,050.02 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 166,526 | 81,252 | 5,203.94 | 2,539.12 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 124,445 | 39,171 | 4,977.80 | 1,566.84 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 134,317 | 49,043 | 5,372.68 | 1,961.72 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 212,215 | 126,441 | 212,215 | 126,441 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,946 | 144,172 | 229,946 | 144,172 |
| map | retained | 100 | values_full | 100 / entries | 1 | 191,194 | 105,920 | 1,911.94 | 1,059.20 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 134,288 | 49,014 | 4,196.50 | 1,531.69 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 134,170 | 48,896 | 5,366.80 | 1,955.84 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 193,035 | 107,761 | 193,035 | 107,761 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,311,805 | 95,226,531 | 953.12 | 952.27 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 193,064 | 107,790 | 193,064 | 107,790 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,211,826 | 96,126,552 | 962.12 | 961.27 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 5,565,090,936 | 5,556,685,084 | 55,650.91 | 55,566.85 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 3,216,301 | 3,130,527 | 100,509.41 | 97,828.97 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 798,456 | 713,182 | 24,951.75 | 22,286.94 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 351,270 | 265,996 | 351,270 | 265,996 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 344,354 | 259,080 | 344,354 | 259,080 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,044,492,926 | 5,044,405,259 | 50,444.93 | 50,444.05 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,613,328,626 | 5,604,922,774 | 56,133.29 | 56,049.23 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 538,233 | 452,959 | 16,819.78 | 14,154.97 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 791,434 | 706,160 | 24,732.31 | 22,067.50 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,512 | 622,738 | 708,512 | 622,738 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 356,078 | 270,304 | 356,078 | 270,304 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,319 | 8,977,545 | 283,228.72 | 280,548.28 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,648 | 2,214,874 | 71,895.25 | 69,214.81 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,951,003 | 2,865,229 | 92,218.84 | 89,538.41 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,562,641,983 | 2,562,554,316 | 25,626.42 | 25,625.54 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,091,695,077 | 3,083,289,225 | 30,916.95 | 30,832.89 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 193,054 | 107,780 | 193,054 | 107,780 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,111,662 | 96,026,388 | 961.12 | 960.26 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,515,307 | 52,430,033 | 1,050.29 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,111,809 | 96,026,535 | 961.12 | 960.27 |
| map | retained | 100,000 | first | 1 / calls | 1 | 193,554 | 108,280 | 193,554 | 108,280 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,311,624 | 104,226,350 | 1,043.12 | 1,042.26 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,011,084 | 96,925,810 | 970.11 | 969.26 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,045,462,225 | 5,045,374,521 | 50,454.62 | 50,453.75 |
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
| map | retained | 100,000 | new | 1 / calls | 1 | 244,920 | 157,614 | 244,920 | 157,614 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 291,219 | 205,445 | 291,219 | 205,445 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,947 | 451,173 | 536,947 | 451,173 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,911,465,968 | 6,894,408,860 | 69,114.66 | 68,944.09 |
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
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,903,419,299 | 5,895,013,447 | 59,034.19 | 58,950.13 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,037,465 | 1,951,691 | 63,670.78 | 60,990.34 |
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
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,957,638 | 2,871,864 | 92,426.19 | 89,745.75 |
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
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,621,206 | 2,535,093 | 26,212.06 | 25,350.93 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 866,502 | 780,389 | 27,078.19 | 24,387.16 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 231,079 | 145,466 | 9,243.16 | 5,818.64 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 190,304 | 104,691 | 190,304 | 104,691 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 193,355 | 107,742 | 193,355 | 107,742 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,382,660 | 5,294,648 | 53,826.60 | 52,946.48 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,333,103 | 5,246,990 | 53,331.03 | 52,469.90 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 215,419 | 129,806 | 8,616.76 | 5,192.24 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 224,962 | 139,349 | 8,998.48 | 5,573.96 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,762 | 295,649 | 381,762 | 295,649 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,814 | 118,701 | 204,814 | 118,701 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,520 | 1,660,407 | 54,578.75 | 51,887.72 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,754,805 | 1,668,692 | 54,837.66 | 52,146.62 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,058,815 | 1,972,702 | 64,337.97 | 61,646.94 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,703,975 | 2,615,963 | 27,039.75 | 26,159.63 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,653,465 | 2,567,352 | 26,534.65 | 25,673.52 |
| map | stable | 100 | find_first | 1 / entries | 1 | 204,506 | 118,893 | 204,506 | 118,893 |
| map | stable | 100 | find_last | 100 / entries | 1 | 282,446 | 196,833 | 2,824.46 | 1,968.33 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 240,967 | 155,354 | 4,724.84 | 3,046.16 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 282,593 | 196,980 | 2,825.93 | 1,969.80 |
| map | stable | 100 | first | 1 / calls | 1 | 205,006 | 119,393 | 205,006 | 119,393 |
| map | stable | 100 | fold | 100 / entries | 1 | 290,617 | 205,004 | 2,906.17 | 2,050.04 |
| map | stable | 100 | for_each | 100 / entries | 1 | 282,777 | 197,164 | 2,827.77 | 1,971.64 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,189,539 | 5,101,540 | 51,895.39 | 51,015.40 |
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
| map | stable | 100 | new | 1 / calls | 1 | 402,287 | 314,689 | 402,287 | 314,689 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,460 | 301,347 | 387,460 | 301,347 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,350 | 294,237 | 380,350 | 294,237 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,253,635 | 5,167,731 | 52,536.35 | 51,677.31 |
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
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,891,684 | 4,805,571 | 48,916.84 | 48,055.71 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,259,715 | 1,173,602 | 39,366.09 | 36,675.06 |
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
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,058,599 | 1,972,486 | 64,331.22 | 61,640.19 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 382,683 | 297,070 | 3,826.83 | 2,970.70 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 256,845 | 171,232 | 8,026.41 | 5,351 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 214,940 | 129,327 | 8,597.60 | 5,173.08 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 224,636 | 139,023 | 8,985.44 | 5,560.92 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,766 | 295,653 | 381,766 | 295,653 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 406,449 | 320,336 | 406,449 | 320,336 |
| map | stable | 100 | values_full | 100 / entries | 1 | 283,601 | 197,988 | 2,836.01 | 1,979.88 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 224,607 | 138,994 | 7,018.97 | 4,343.56 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 224,489 | 138,876 | 8,979.56 | 5,555.04 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 206,142 | 120,529 | 206,142 | 120,529 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,521,600 | 98,435,987 | 985.22 | 984.36 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 206,171 | 120,558 | 206,171 | 120,558 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,421,621 | 99,336,008 | 994.22 | 993.36 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 6,146,781,122 | 6,138,342,048 | 61,467.81 | 61,383.42 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 3,636,647 | 3,550,534 | 113,645.22 | 110,954.19 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 252,955 | 167,342 | 7,904.84 | 5,229.44 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 204,469 | 118,856 | 204,469 | 118,856 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 197,553 | 111,940 | 197,553 | 111,940 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,065,926,473 | 6,065,838,445 | 60,659.26 | 60,658.38 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,210,830,158 | 6,202,391,084 | 62,108.30 | 62,023.91 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 232,996 | 147,383 | 7,281.12 | 4,605.72 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 245,933 | 160,320 | 7,685.41 | 5,010 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,551 | 555,438 | 641,551 | 555,438 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,199 | 123,086 | 209,199 | 123,086 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,352 | 8,671,239 | 273,667.25 | 270,976.22 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,714,681 | 2,628,568 | 84,833.78 | 82,142.75 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,444,510 | 3,358,397 | 107,640.94 | 104,949.91 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,071,299,472 | 3,071,211,444 | 30,712.99 | 30,712.11 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,164,525,409 | 3,156,086,335 | 31,645.25 | 31,560.86 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 206,161 | 120,548 | 206,161 | 120,548 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,321,457 | 99,235,844 | 993.21 | 992.36 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,168,150 | 54,082,537 | 1,083.34 | 1,081.63 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,321,604 | 99,235,991 | 993.22 | 992.36 |
| map | stable | 100,000 | first | 1 / calls | 1 | 206,661 | 121,048 | 206,661 | 121,048 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,521,419 | 107,435,806 | 1,075.21 | 1,074.36 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,220,879 | 100,135,266 | 1,002.21 | 1,001.35 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,063,077,351 | 6,062,989,297 | 60,630.77 | 60,629.89 |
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
| map | stable | 100,000 | new | 1 / calls | 1 | 402,567 | 314,925 | 402,567 | 314,925 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,351 | 298,238 | 384,351 | 298,238 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,079 | 383,966 | 470,079 | 383,966 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,730,473,537 | 7,713,346,592 | 77,304.74 | 77,133.47 |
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
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,678,783,526 | 6,670,344,452 | 66,787.84 | 66,703.44 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,396,611 | 2,310,498 | 74,894.09 | 72,203.06 |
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
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,450,920 | 3,364,807 | 107,841.25 | 105,150.22 |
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
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,793,779 | 1,707,470 | 56,055.59 | 53,358.44 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 222,387 | 136,312 | 222,387 | 136,312 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,359 | 10,469 | 95,359 | 10,469 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,495 | 27,366 | 112,495 | 27,366 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,825 | 59,696 | 4,525.78 | 1,865.50 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,725 | 103,596 | 1,887.25 | 1,035.96 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 240,301 | 155,172 | 2,403.01 | 1,551.72 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,372 | 102,243 | 1,873.72 | 1,022.43 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,817 | 153,688 | 2,388.17 | 1,536.88 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,368 | 10,478 | 95,368 | 10,478 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,051,944 | 4,966,083 | 50,519.44 | 49,660.83 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,564,524 | 2,478,711 | 80,141.38 | 77,459.72 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,494 | 40,637 | 126,494 | 40,637 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 337,553 | 251,841 | 337,553 | 251,841 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 111,586 | 26,457 | 111,586 | 26,457 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 245,333 | 159,939 | 245,333 | 159,939 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 235,205 | 149,811 | 235,205 | 149,811 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 218,190 | 133,061 | 2,181.90 | 1,330.61 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 259,925 | 174,796 | 2,599.25 | 1,747.96 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 233,095 | 147,701 | 233,095 | 147,701 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 91,295 | 6,405 | 91,295 | 6,405 |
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
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,537,532 | 2,451,451 | 79,297.88 | 76,607.84 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 855,514 | 769,081 | 855,514 | 769,081 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,835 | 10,701 | 95,835 | 10,701 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 280,119 | 194,632 | 280,119 | 194,632 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,783 | 376,296 | 14,430.72 | 11,759.25 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,287,208 | 97,201,721 | 972.87 | 972.02 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,767,792 | 149,682,305 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,287,527 | 96,202,040 | 962.88 | 962.02 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,767,546 | 148,682,059 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,844 | 10,710 | 95,844 | 10,710 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,528,359,884 | 5,511,535,312 | 55,283.60 | 55,115.35 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 25,088,799 | 25,002,715 | 784,024.97 | 781,334.84 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,943 | 202,844 | 288,943 | 202,844 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,756,063 | 1,669,993 | 1,756,063 | 1,669,993 |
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
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,166,855 | 2,080,299 | 67,714.22 | 65,009.34 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,408 | 305,103 | 391,408 | 305,103 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,102 | 10,990 | 96,102 | 10,990 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 202,231 | 116,628 | 202,231 | 116,628 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 235,353 | 149,750 | 7,354.78 | 4,679.69 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,684 | 197,081 | 2,826.84 | 1,970.81 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,452 | 248,849 | 3,344.52 | 2,488.49 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 281,329 | 195,726 | 2,813.29 | 1,957.26 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 332,972 | 247,369 | 3,329.72 | 2,473.69 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,111 | 10,999 | 96,111 | 10,999 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,444,237 | 5,358,049 | 54,442.37 | 53,580.49 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,029,391 | 2,943,205 | 94,668.47 | 91,975.16 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 216,443 | 130,247 | 216,443 | 130,247 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 513,572 | 427,386 | 513,572 | 427,386 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 201,264 | 115,661 | 201,264 | 115,661 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 355,590 | 269,846 | 355,590 | 269,846 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 348,916 | 263,172 | 348,916 | 263,172 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 326,533 | 240,930 | 3,265.33 | 2,409.30 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 390,188 | 304,585 | 3,901.88 | 3,045.85 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 336,034 | 250,290 | 336,034 | 250,290 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 92,038 | 6,926 | 92,038 | 6,926 |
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
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,037,357 | 2,950,706 | 94,917.41 | 92,209.56 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 953,401 | 866,608 | 953,401 | 866,608 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,705 | 11,339 | 96,705 | 11,339 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 213,355 | 127,616 | 213,355 | 127,616 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 395,773 | 310,034 | 12,367.91 | 9,688.56 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,420 | 101,643,567 | 1,017.29 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,691 | 154,673,838 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,728,708 | 100,642,855 | 1,007.29 | 1,006.43 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,079 | 153,673,226 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,714 | 11,348 | 96,714 | 11,348 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,565,836,907 | 6,548,957,717 | 65,658.37 | 65,489.58 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,755,234 | 23,668,922 | 742,351.06 | 739,653.81 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 223,101 | 136,661 | 223,101 | 136,661 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,872,501 | 1,786,065 | 1,872,501 | 1,786,065 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 212,515 | 126,662 | 212,515 | 126,662 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 520,185 | 434,570 | 520,185 | 434,570 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 508,653 | 423,057 | 508,653 | 423,057 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,927,349 | 158,841,496 | 1,589.27 | 1,588.41 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,025,752 | 226,939,899 | 2,270.26 | 2,269.40 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 342,748 | 257,152 | 342,748 | 257,152 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,755 | 7,288 | 92,755 | 7,288 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 8,474,778 | 8,389,004 | 84,747.78 | 83,890.04 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 3,002,637 | 2,916,863 | 93,832.41 | 91,151.97 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,237 | 92,347 | 177,237 | 92,347 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,497 | 91,607 | 176,497 | 91,607 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 187,223 | 101,949 | 62,407.67 | 33,983 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 190,006 | 104,732 | 190,006 | 104,732 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 632,960 | 545,658 | 24,344.62 | 20,986.85 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 550,816 | 463,806 | 27,540.80 | 23,190.30 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 451,744 | 365,168 | 30,116.27 | 24,344.53 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 434,838 | 349,948 | 4,348.38 | 3,499.48 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,153,588 | 1,064,392 | 11,535.88 | 10,643.92 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 380,711 | 294,937 | 380,711 | 294,937 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 201,250 | 115,993 | 201,250 | 115,993 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 444,689 | 358,031 | 13,896.53 | 11,188.47 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 180,085 | 94,811 | 180,085 | 94,811 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 233,123 | 148,233 | 7,285.09 | 4,632.28 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,566 | 91,676 | 176,566 | 91,676 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 378,087 | 292,313 | 378,087 | 292,313 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,834,638 | 1,749,248 | 57,332.44 | 54,664 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 394,310 | 308,920 | 394,310 | 308,920 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,336 | 10,446 | 95,336 | 10,446 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 1,160,232 | 1,071,036 | 11,602.32 | 10,710.36 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 446,109 | 359,444 | 13,940.91 | 11,232.62 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 435,122 | 350,232 | 4,351.22 | 3,502.32 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 432,597 | 347,707 | 4,325.97 | 3,477.07 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 197,800 | 112,526 | 197,800 | 112,526 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,323 | 10,433 | 95,323 | 10,433 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 181,521 | 96,247 | 181,521 | 96,247 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 176,075 | 91,185 | 176,075 | 91,185 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 405,640 | 318,365 | 405,640 | 318,365 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 456,572 | 369,907 | 14,267.88 | 11,559.59 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 448,073 | 361,703 | 18,669.71 | 15,070.96 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,966,511 | 3,880,898 | 39,665.11 | 38,808.98 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 1,276,883 | 1,187,687 | 12,768.83 | 11,876.87 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,689 | 129,799 | 214,689 | 129,799 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 494,508 | 407,843 | 15,453.38 | 12,745.09 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 377,374 | 291,600 | 377,374 | 291,600 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 393,597 | 308,207 | 393,597 | 308,207 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 484,934 | 398,669 | 19,397.36 | 15,946.76 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 488,933 | 402,688 | 19,557.32 | 16,107.52 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 397,941 | 312,167 | 397,941 | 312,167 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,824 | 107,434 | 192,824 | 107,434 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 380,698 | 294,924 | 380,698 | 294,924 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 395,672 | 310,282 | 395,672 | 310,282 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 400,555 | 314,781 | 400,555 | 314,781 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,233 | 90,843 | 176,233 | 90,843 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,158,195 | 1,068,999 | 11,581.95 | 10,689.99 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 432,281 | 347,391 | 4,322.81 | 3,473.91 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 1,153,954 | 1,064,758 | 11,539.54 | 10,647.58 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,152,114 | 1,062,918 | 11,521.14 | 10,629.18 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 23,168,183,983 | 23,159,778,142 | 231,681.84 | 231,597.78 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 12,083,097 | 11,997,323 | 377,596.78 | 374,916.34 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,823 | 253,933 | 338,823 | 253,933 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,083 | 173,193 | 258,083 | 173,193 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 267,164 | 181,911 | 89,054.67 | 60,637 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 269,823 | 184,570 | 269,823 | 184,570 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 712,473 | 625,271 | 27,402.81 | 24,048.88 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 630,291 | 543,390 | 31,514.55 | 27,169.50 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 530,731 | 444,594 | 35,382.07 | 29,639.60 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 311,492,839 | 311,407,949 | 3,114.93 | 3,114.08 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 939,638,392 | 939,546,513 | 9,396.38 | 9,395.47 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 1,048,952 | 963,178 | 1,048,952 | 963,178 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 388,164 | 302,890 | 388,164 | 302,890 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 5,141,045 | 5,054,476 | 160,657.66 | 157,952.38 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 341,662 | 256,388 | 341,662 | 256,388 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 364,756 | 279,866 | 11,398.62 | 8,745.81 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,152 | 173,262 | 258,152 | 173,262 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 1,044,255 | 958,481 | 1,044,255 | 958,481 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,174,973 | 4,089,583 | 130,467.91 | 127,799.47 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 1,160,918 | 1,075,528 | 1,160,918 | 1,075,528 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 946,238,230 | 946,146,351 | 9,462.38 | 9,461.46 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 3,047,456 | 2,960,774 | 95,233 | 92,524.19 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 311,492,917 | 311,408,027 | 3,114.93 | 3,114.08 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 309,392,698 | 309,307,808 | 3,093.93 | 3,093.08 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 377,364 | 292,090 | 377,364 | 292,090 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 342,991 | 257,717 | 342,991 | 257,717 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,665 | 172,775 | 257,665 | 172,775 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 565,640 | 478,365 | 565,640 | 478,365 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 3,049,709 | 2,963,401 | 95,303.41 | 92,606.28 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,575,899 | 3,489,501 | 111,746.84 | 109,046.91 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 13,417,064,300 | 13,400,300,790 | 134,170.64 | 134,003.01 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 21,626,670 | 21,534,901 | 84,479.18 | 84,120.71 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,568 | 18,678 | 103,568 | 18,678 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 3,471,134 | 3,384,998 | 108,472.94 | 105,781.19 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 1,043,542 | 957,768 | 1,043,542 | 957,768 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 1,160,205 | 1,074,815 | 1,160,205 | 1,074,815 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,497,493 | 3,410,806 | 109,296.66 | 106,587.69 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,500,871 | 3,414,563 | 109,402.22 | 106,705.09 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 948,873 | 863,099 | 948,873 | 863,099 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,533 | 208,143 | 293,533 | 208,143 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 1,048,939 | 963,165 | 1,048,939 | 963,165 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 1,163,866 | 1,078,476 | 1,163,866 | 1,078,476 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 953,560 | 867,786 | 953,560 | 867,786 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,819 | 172,429 | 257,819 | 172,429 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 944,637,793 | 944,545,914 | 9,446.38 | 9,445.46 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 309,392,382 | 309,307,492 | 3,093.92 | 3,093.07 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 939,638,552 | 939,546,673 | 9,396.39 | 9,395.47 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 938,637,918 | 938,546,039 | 9,386.38 | 9,385.46 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 9,541,903 | 9,455,790 | 95,419.03 | 94,557.90 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,494,408 | 3,408,295 | 109,200.25 | 106,509.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,897 | 18,657 | 103,897 | 18,657 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,997 | 17,757 | 102,997 | 17,757 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 269,316 | 183,820 | 89,772 | 61,273.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 274,724 | 189,228 | 274,724 | 189,228 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 732,307 | 644,727 | 28,165.65 | 24,797.19 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 648,953 | 561,623 | 32,447.65 | 28,081.15 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 545,452 | 458,577 | 36,363.47 | 30,571.80 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 457,342 | 372,102 | 4,573.42 | 3,721.02 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,270,311 | 1,181,056 | 12,703.11 | 11,810.56 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 548,176 | 462,063 | 548,176 | 462,063 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 207,623 | 122,264 | 207,623 | 122,264 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 672,532 | 585,783 | 21,016.62 | 18,305.72 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 266,695 | 181,082 | 266,695 | 181,082 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 308,103 | 222,863 | 9,628.22 | 6,964.47 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 103,070 | 17,830 | 103,070 | 17,830 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 541,056 | 454,943 | 541,056 | 454,943 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 2,008,377 | 1,922,637 | 62,761.78 | 60,082.41 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 556,455 | 470,715 | 556,455 | 470,715 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,320 | 11,094 | 96,320 | 11,094 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 1,276,955 | 1,187,700 | 12,769.55 | 11,877 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 541,960 | 455,232 | 16,936.25 | 14,226 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 457,626 | 372,386 | 4,576.26 | 3,723.86 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 455,101 | 369,861 | 4,551.01 | 3,698.61 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 204,410 | 118,797 | 204,410 | 118,797 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 268,131 | 182,518 | 268,131 | 182,518 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,579 | 17,339 | 102,579 | 17,339 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 566,405 | 478,908 | 566,405 | 478,908 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 552,703 | 465,695 | 17,271.97 | 14,552.97 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 541,430 | 454,729 | 22,559.58 | 18,947.04 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 4,042,767 | 3,956,696 | 40,427.67 | 39,566.96 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 1,415,462 | 1,326,207 | 14,154.62 | 13,262.07 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,722 | 55,482 | 140,722 | 55,482 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 591,928 | 504,920 | 18,497.75 | 15,778.75 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 540,343 | 454,230 | 540,343 | 454,230 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 555,742 | 470,002 | 555,742 | 470,002 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 578,527 | 492,180 | 23,141.08 | 19,687.20 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 582,590 | 496,002 | 23,303.60 | 19,840.08 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 567,751 | 481,638 | 567,751 | 481,638 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,278 | 113,538 | 199,278 | 113,538 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 548,163 | 462,050 | 548,163 | 462,050 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 559,800 | 474,060 | 559,800 | 474,060 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 575,090 | 488,977 | 575,090 | 488,977 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,687 | 96,947 | 182,687 | 96,947 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,274,918 | 1,185,663 | 12,749.18 | 11,856.63 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 454,785 | 369,545 | 4,547.85 | 3,695.45 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 1,270,677 | 1,181,422 | 12,706.77 | 11,814.22 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,268,837 | 1,179,582 | 12,688.37 | 11,795.82 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 24,899,206,059 | 24,890,766,985 | 248,992.06 | 248,907.67 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 13,487,629 | 13,401,516 | 421,488.41 | 418,797.38 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 108,162 | 22,939 | 108,162 | 22,939 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,262 | 22,039 | 107,262 | 22,039 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 349,463 | 263,902 | 116,487.67 | 87,967.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 274,537 | 189,062 | 274,537 | 189,062 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 814,156 | 726,773 | 31,313.69 | 27,952.81 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 729,409 | 642,270 | 36,470.45 | 32,113.50 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 626,837 | 540,229 | 41,789.13 | 36,015.27 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 329,219,211 | 329,133,971 | 3,292.19 | 3,291.34 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 972,054,122 | 971,961,787 | 9,720.54 | 9,719.62 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 1,222,854 | 1,136,741 | 1,222,854 | 1,136,741 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 317,214 | 231,601 | 317,214 | 231,601 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,369,802 | 3,283,100 | 105,306.31 | 102,596.88 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 190,712 | 105,099 | 190,712 | 105,099 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 663,504 | 578,382 | 20,734.50 | 18,074.44 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 107,096 | 21,856 | 107,096 | 21,856 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 1,050,886 | 964,773 | 1,050,886 | 964,773 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,450,741 | 4,365,119 | 139,085.66 | 136,409.97 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 1,088,846 | 1,003,106 | 1,088,846 | 1,003,106 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 978,653,960 | 978,561,625 | 9,786.54 | 9,785.62 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,825,769 | 2,739,002 | 88,305.28 | 85,593.81 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 329,219,289 | 329,134,049 | 3,292.19 | 3,291.34 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 327,119,070 | 327,033,830 | 3,271.19 | 3,270.34 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 226,414 | 140,801 | 226,414 | 140,801 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 192,000 | 106,386 | 192,000 | 106,386 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,844 | 21,608 | 106,844 | 21,608 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 727,981 | 640,484 | 727,981 | 640,484 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,828,298 | 2,741,629 | 88,384.31 | 85,675.91 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,118,953 | 3,032,205 | 97,467.28 | 94,756.41 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 14,201,636,412 | 14,184,829,582 | 142,016.36 | 141,848.30 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 19,632,062 | 19,540,487 | 76,687.74 | 76,330.03 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,752 | 19,526 | 104,752 | 19,526 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,249,489 | 3,162,992 | 101,546.53 | 98,843.50 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 1,050,173 | 964,060 | 1,050,173 | 964,060 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 1,088,133 | 1,002,393 | 1,088,133 | 1,002,393 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,192,777 | 3,106,005 | 99,774.28 | 97,062.66 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,203,652 | 3,116,983 | 100,114.12 | 97,405.72 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 1,284,363 | 1,198,250 | 1,284,363 | 1,198,250 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,874 | 138,134 | 223,874 | 138,134 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 1,222,841 | 1,136,728 | 1,222,841 | 1,136,728 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 1,098,556 | 1,012,816 | 1,098,556 | 1,012,816 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 1,296,325 | 1,210,212 | 1,296,325 | 1,210,212 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,160 | 102,420 | 188,160 | 102,420 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 977,053,523 | 976,961,188 | 9,770.54 | 9,769.61 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 327,118,754 | 327,033,514 | 3,271.19 | 3,270.34 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 972,054,282 | 971,961,947 | 9,720.54 | 9,719.62 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 971,053,648 | 970,961,313 | 9,710.54 | 9,709.61 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,557,166 | 1,471,301 | 48,661.44 | 45,978.16 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 312,588 | 226,692 | 312,588 | 226,692 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 199,342 | 113,446 | 199,342 | 113,446 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,311 | 10,421 | 95,311 | 10,421 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,025,463 | 2,939,827 | 30,254.63 | 29,398.27 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,104,123 | 1,018,258 | 34,503.84 | 31,820.56 |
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
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,684,694 | 3,598,943 | 115,146.69 | 112,466.97 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,569,242 | 1,483,346 | 1,569,242 | 1,483,346 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,615 | 1,105,719 | 1,191,615 | 1,105,719 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,431 | 10,541 | 95,431 | 10,541 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,437 | 10,547 | 95,437 | 10,547 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,965,438,461 | 8,948,627,889 | 89,654.38 | 89,486.28 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,439,543 | 22,353,792 | 701,235.72 | 698,556 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,712,494 | 2,626,598 | 2,712,494 | 2,626,598 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,712,494 | 2,626,598 | 2,712,494 | 2,626,598 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 180,033 | 94,137 | 180,033 | 94,137 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 180,008 | 94,112 | 180,008 | 94,112 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,711,190 | 2,625,294 | 2,711,190 | 2,625,294 |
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
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,575,237 | 1,489,036 | 49,226.16 | 46,532.38 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 474,173 | 387,969 | 474,173 | 387,969 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 363,164 | 276,960 | 363,164 | 276,960 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 96,101 | 10,989 | 96,101 | 10,989 |
| rtree | stable | 100 | len | 1 / call | 1 | 96,107 | 10,995 | 96,107 | 10,995 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,236,261 | 3,150,284 | 32,362.61 | 31,502.84 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,306,626 | 1,220,425 | 40,832.06 | 38,138.28 |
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
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,900,101 | 3,814,004 | 121,878.16 | 119,187.62 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,731,269 | 1,645,151 | 1,731,269 | 1,645,151 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,276,383 | 1,190,265 | 1,276,383 | 1,190,265 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,335 | 11,109 | 96,335 | 11,109 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,341 | 11,115 | 96,341 | 11,115 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,238,741,829 | 9,221,849,899 | 92,387.42 | 92,218.50 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,882,041 | 19,795,944 | 621,313.78 | 618,623.25 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,250,397 | 2,164,134 | 2,250,397 | 2,164,134 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,250,397 | 2,164,134 | 2,250,397 | 2,164,134 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 182,905 | 96,787 | 182,905 | 96,787 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 183,156 | 96,893 | 183,156 | 96,893 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,251,528 | 2,165,410 | 2,251,528 | 2,165,410 |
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
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 2,432,551 | 2,346,777 | 24,325.51 | 23,467.77 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,561,433 | 1,475,659 | 48,794.78 | 46,114.34 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,883 | 6,493 | 91,883 | 6,493 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 294,631 | 209,388 | 9,207.22 | 6,543.38 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 382,867 | 297,624 | 11,964.59 | 9,300.75 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,985,500 | 4,897,854 | 49,855 | 48,978.54 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,817,245 | 4,731,482 | 48,172.45 | 47,314.82 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,630,328 | 2,542,568 | 26,303.28 | 25,425.68 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,998,317 | 2,912,543 | 29,983.17 | 29,125.43 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,376,802 | 1,291,173 | 43,025.06 | 40,349.16 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,830,137 | 1,744,508 | 57,191.78 | 54,515.88 |
| set | retained | 100 | find-first | 1 / keys | 1 | 110,068 | 24,794 | 110,068 | 24,794 |
| set | retained | 100 | find-last | 100 / keys | 1 | 162,155 | 76,881 | 1,621.55 | 768.81 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 162,243 | 76,969 | 1,622.43 | 769.69 |
| set | retained | 100 | first | 1 / call | 1 | 110,469 | 25,195 | 110,469 | 25,195 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 161,478 | 76,204 | 1,614.78 | 762.04 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 162,169 | 76,895 | 1,621.69 | 768.95 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,801,673 | 4,714,000 | 48,016.73 | 47,140 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 294,440 | 209,197 | 9,201.25 | 6,537.41 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 382,260 | 297,017 | 11,945.62 | 9,281.78 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,358,844 | 1,273,101 | 42,463.88 | 39,784.41 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,812,456 | 1,726,713 | 56,639.25 | 53,959.78 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 213,169 | 127,395 | 213,169 | 127,395 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,641,642 | 2,553,882 | 26,416.42 | 25,538.82 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,946,257 | 2,860,483 | 29,462.57 | 28,604.83 |
| set | retained | 100 | is-empty | 1 / call | 1 | 95,307 | 10,417 | 95,307 | 10,417 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 120,882 | 35,608 | 4,835.28 | 1,424.32 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 163,355 | 78,081 | 1,633.55 | 780.81 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 124,010 | 38,736 | 3,875.31 | 1,210.50 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 131,509 | 46,235 | 4,109.66 | 1,444.84 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 170,160 | 84,886 | 1,701.60 | 848.86 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 126,604 | 41,330 | 3,956.38 | 1,291.56 |
| set | retained | 100 | last | 1 / call | 1 | 114,251 | 28,977 | 114,251 | 28,977 |
| set | retained | 100 | len | 1 / call | 1 | 95,316 | 10,426 | 95,316 | 10,426 |
| set | retained | 100 | new-empty | 1 / call | 1 | 256,492 | 169,217 | 256,492 | 169,217 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,332,565 | 2,246,791 | 72,892.66 | 70,212.22 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,334,335 | 2,248,561 | 72,947.97 | 70,267.53 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,545,527 | 4,459,951 | 45,455.27 | 44,599.51 |
| set | retained | 100 | range-empty | 1 / call | 1 | 110,117 | 24,843 | 110,117 | 24,843 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 135,896 | 50,622 | 4,246.75 | 1,581.94 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 141,773 | 56,499 | 4,430.41 | 1,765.59 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 135,460 | 50,186 | 4,233.12 | 1,568.31 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 141,987 | 56,713 | 4,437.09 | 1,772.28 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 708,487 | 622,744 | 22,140.22 | 19,460.75 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,324,873 | 2,239,130 | 72,652.28 | 69,972.81 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,500,494 | 3,414,720 | 35,004.94 | 34,147.20 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 707,833 | 622,090 | 22,119.78 | 19,440.31 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,333,269 | 2,247,526 | 72,914.66 | 70,235.19 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,376,638 | 1,291,009 | 43,019.94 | 40,344.03 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,829,973 | 1,744,344 | 57,186.66 | 54,510.75 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 239,431 | 154,157 | 2,394.31 | 1,541.57 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 123,207 | 37,933 | 3,850.22 | 1,185.41 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 125,667 | 40,393 | 3,927.09 | 1,262.28 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,440,009 | 7,352,249 | 74,400.09 | 73,522.49 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,288,037 | 9,116,489 | 46,440.18 | 45,582.44 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 194,338 | 109,064 | 194,338 | 109,064 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,575,918 | 65,490,644 | 655.76 | 654.91 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 194,320 | 109,046 | 194,320 | 109,046 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,575,898 | 65,490,624 | 655.76 | 654.91 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 4,668,911,759 | 4,660,505,918 | 46,689.12 | 46,605.06 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,726,533 | 1,640,759 | 53,954.16 | 51,273.72 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 92,003 | 6,613 | 92,003 | 6,613 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 537,452 | 452,323 | 16,795.38 | 14,135.09 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 763,472 | 678,343 | 23,858.50 | 21,198.22 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,158,299,184 | 5,158,211,528 | 51,582.99 | 51,582.12 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,359,866,211 | 5,351,460,370 | 53,598.66 | 53,514.60 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,607,591,015 | 2,607,503,255 | 26,075.91 | 26,075.03 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,518,398,233 | 3,509,992,381 | 35,183.98 | 35,099.92 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,089,574 | 2,003,800 | 65,299.19 | 62,618.75 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,441,484 | 2,355,710 | 76,296.38 | 73,615.94 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 194,286 | 109,012 | 194,286 | 109,012 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,375,779 | 65,290,505 | 653.76 | 652.91 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,375,867 | 65,290,593 | 653.76 | 652.91 |
| set | retained | 100,000 | first | 1 / call | 1 | 194,687 | 109,413 | 194,687 | 109,413 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,275,082 | 65,189,808 | 652.75 | 651.90 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,875,173 | 65,789,899 | 658.75 | 657.90 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,996,932,698 | 4,996,845,025 | 49,969.33 | 49,968.45 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 537,645 | 452,516 | 16,801.41 | 14,141.12 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 763,249 | 678,120 | 23,851.53 | 21,191.25 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,094,743 | 2,009,114 | 65,460.72 | 62,784.81 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,433,044 | 2,347,415 | 76,032.62 | 73,356.72 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 545,472 | 459,698 | 545,472 | 459,698 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,607,190,749 | 2,607,102,989 | 26,071.91 | 26,071.03 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,556,983,321 | 3,548,577,469 | 35,569.83 | 35,485.77 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 95,427 | 10,537 | 95,427 | 10,537 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 532,928 | 447,654 | 16,654 | 13,989.19 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,475,759 | 66,390,485 | 664.76 | 663.90 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 368,946 | 283,672 | 11,529.56 | 8,864.75 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 498,912 | 413,638 | 15,591 | 12,926.19 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,653,023 | 69,567,749 | 696.53 | 695.68 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 501,826 | 416,552 | 15,682.06 | 13,017.25 |
| set | retained | 100,000 | last | 1 / call | 1 | 402,837 | 317,563 | 402,837 | 317,563 |
| set | retained | 100,000 | len | 1 / call | 1 | 95,436 | 10,546 | 95,436 | 10,546 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 256,492 | 169,217 | 256,492 | 169,217 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,789,835 | 2,704,061 | 87,182.34 | 84,501.91 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,294,265 | 3,208,491 | 102,945.78 | 100,265.34 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,057,784,684 | 6,040,985,872 | 60,577.85 | 60,409.86 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 355,705 | 270,431 | 355,705 | 270,431 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 539,923 | 454,649 | 16,872.59 | 14,207.78 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 587,988 | 502,714 | 18,374.62 | 15,709.81 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 539,459 | 454,185 | 16,858.09 | 14,193.28 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 587,607 | 502,333 | 18,362.72 | 15,697.91 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 91,113 | 6,223 | 91,113 | 6,223 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,222,308 | 1,136,679 | 38,197.12 | 35,521.22 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,794,830 | 2,709,201 | 87,338.44 | 84,662.53 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,124,184,016 | 5,115,778,175 | 51,241.84 | 51,157.78 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,221,686 | 1,136,057 | 38,177.69 | 35,501.78 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,803,182 | 2,717,553 | 87,599.44 | 84,923.53 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,133,017 | 2,047,243 | 66,656.78 | 63,976.34 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,457,043 | 2,371,269 | 76,782.59 | 74,102.16 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,775,535 | 142,690,261 | 1,427.76 | 1,426.90 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 368,143 | 282,869 | 11,504.47 | 8,839.66 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 500,667 | 415,393 | 15,645.84 | 12,981.03 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,709,314,848 | 7,709,227,088 | 77,093.15 | 77,092.27 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,814,710,831 | 9,797,899,127 | 49,073.55 | 48,989.50 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 199,661 | 114,048 | 199,661 | 114,048 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 255,171 | 169,558 | 2,551.71 | 1,695.58 |
| set | stable | 100 | any-first | 1 / keys | 1 | 199,643 | 114,030 | 199,643 | 114,030 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 255,151 | 169,538 | 2,551.51 | 1,695.38 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,865,174 | 2,779,061 | 28,651.74 | 27,790.61 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,909,306 | 1,823,193 | 59,665.81 | 56,974.78 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 172,826 | 87,214 | 172,826 | 87,214 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 603,925 | 518,332 | 18,872.66 | 16,197.88 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 692,161 | 606,568 | 21,630.03 | 18,955.25 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,461,085 | 5,373,078 | 54,610.85 | 53,730.78 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,303,780 | 5,217,667 | 53,037.80 | 52,176.67 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,943,229 | 2,855,108 | 29,432.29 | 28,551.08 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,015,571 | 3,929,458 | 40,155.71 | 39,294.58 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,762,217 | 1,676,238 | 55,069.28 | 52,382.44 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,053,609 | 1,967,630 | 64,175.28 | 61,488.44 |
| set | stable | 100 | find-first | 1 / keys | 1 | 199,609 | 113,996 | 199,609 | 113,996 |
| set | stable | 100 | find-last | 100 / keys | 1 | 254,832 | 169,219 | 2,548.32 | 1,692.19 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 254,920 | 169,307 | 2,549.20 | 1,693.07 |
| set | stable | 100 | first | 1 / call | 1 | 200,010 | 114,397 | 200,010 | 114,397 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 254,155 | 168,542 | 2,541.55 | 1,685.42 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 254,846 | 169,233 | 2,548.46 | 1,692.33 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,266,109 | 5,178,097 | 52,661.09 | 51,780.97 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 603,734 | 518,141 | 18,866.69 | 16,191.91 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 691,554 | 605,961 | 21,611.06 | 18,936.28 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,744,259 | 1,658,166 | 54,508.09 | 51,817.69 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,035,928 | 1,949,835 | 63,622.75 | 60,932.34 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 382,709 | 296,596 | 382,709 | 296,596 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,954,543 | 2,866,422 | 29,545.43 | 28,664.22 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,963,119 | 3,877,006 | 39,631.19 | 38,770.06 |
| set | stable | 100 | is-empty | 1 / call | 1 | 96,130 | 11,018 | 96,130 | 11,018 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 211,207 | 125,594 | 8,448.28 | 5,023.76 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 256,032 | 170,419 | 2,560.32 | 1,704.19 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 214,335 | 128,722 | 6,697.97 | 4,022.56 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 221,834 | 136,221 | 6,932.31 | 4,256.91 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 262,837 | 177,224 | 2,628.37 | 1,772.24 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 216,929 | 131,316 | 6,779.03 | 4,103.62 |
| set | stable | 100 | last | 1 / call | 1 | 203,792 | 118,179 | 203,792 | 118,179 |
| set | stable | 100 | len | 1 / call | 1 | 96,139 | 11,027 | 96,139 | 11,027 |
| set | stable | 100 | new-empty | 1 / call | 1 | 411,106 | 323,609 | 411,106 | 323,609 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,812,735 | 2,726,622 | 87,897.97 | 85,206.94 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,812,450 | 2,726,337 | 87,889.06 | 85,198.03 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,180,428 | 5,094,502 | 51,804.28 | 50,945.02 |
| set | stable | 100 | range-empty | 1 / call | 1 | 199,658 | 114,045 | 199,658 | 114,045 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 227,005 | 141,392 | 7,093.91 | 4,418.50 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 232,878 | 147,265 | 7,277.44 | 4,602.03 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 226,565 | 140,952 | 7,080.16 | 4,404.75 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 233,092 | 147,479 | 7,284.12 | 4,608.72 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 91,936 | 6,824 | 91,936 | 6,824 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,016,878 | 930,785 | 31,777.44 | 29,087.03 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,805,065 | 2,718,972 | 87,658.28 | 84,967.88 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,145,165 | 4,059,052 | 41,451.65 | 40,590.52 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,016,224 | 930,131 | 31,757 | 29,066.59 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,813,461 | 2,727,368 | 87,920.66 | 85,230.25 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,762,042 | 1,676,063 | 55,063.81 | 52,376.97 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,053,434 | 1,967,455 | 64,169.81 | 61,482.97 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 332,108 | 246,495 | 3,321.08 | 2,464.95 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 213,532 | 127,919 | 6,672.88 | 3,997.47 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 215,992 | 130,379 | 6,749.75 | 4,074.34 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,456,037 | 8,367,916 | 84,560.37 | 83,679.16 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,666,971 | 10,494,745 | 53,334.86 | 52,473.72 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 207,601 | 121,988 | 207,601 | 121,988 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,145,437 | 69,059,824 | 691.45 | 690.60 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 207,583 | 121,970 | 207,583 | 121,970 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,145,417 | 69,059,804 | 691.45 | 690.60 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 5,285,671,930 | 5,277,232,856 | 52,856.72 | 52,772.33 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 2,023,619 | 1,937,506 | 63,238.09 | 60,547.06 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 172,946 | 87,334 | 172,946 | 87,334 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,038,334 | 952,855 | 32,447.94 | 29,776.72 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,184,354 | 1,098,875 | 37,011.06 | 34,339.84 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,205,248,940 | 6,205,160,923 | 62,052.49 | 62,051.61 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,150,690,684 | 6,142,251,610 | 61,506.91 | 61,422.52 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,131,618,765 | 3,131,530,644 | 31,316.19 | 31,315.31 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,836,444,922 | 4,828,005,848 | 48,364.45 | 48,280.06 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,586,583 | 2,500,470 | 80,830.72 | 78,139.69 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,940,782 | 2,854,669 | 91,899.44 | 89,208.41 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 207,549 | 121,936 | 207,549 | 121,936 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,945,298 | 68,859,685 | 689.45 | 688.60 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,945,386 | 68,859,773 | 689.45 | 688.60 |
| set | stable | 100,000 | first | 1 / call | 1 | 207,950 | 122,337 | 207,950 | 122,337 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,844,601 | 68,758,988 | 688.45 | 687.59 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,444,692 | 69,359,079 | 694.45 | 693.59 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,039,722,278 | 6,039,634,266 | 60,397.22 | 60,396.34 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,038,527 | 953,048 | 32,453.97 | 29,782.75 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,184,131 | 1,098,652 | 37,004.09 | 34,332.88 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,591,763 | 2,505,784 | 80,992.59 | 78,305.75 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,932,353 | 2,846,374 | 91,636.03 | 88,949.19 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 478,500 | 392,387 | 478,500 | 392,387 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,131,249,805 | 3,131,161,684 | 31,312.50 | 31,311.62 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,874,884,464 | 4,866,445,390 | 48,748.84 | 48,664.45 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 96,475 | 11,249 | 96,475 | 11,249 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 227,759 | 142,146 | 7,117.47 | 4,442.06 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,045,278 | 69,959,665 | 700.45 | 699.60 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 222,993 | 137,380 | 6,968.53 | 4,293.12 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 272,226 | 186,613 | 8,507.06 | 5,831.66 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,494,171 | 73,408,558 | 734.94 | 734.09 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 275,140 | 189,527 | 8,598.12 | 5,922.72 |
| set | stable | 100,000 | last | 1 / call | 1 | 255,367 | 169,754 | 255,367 | 169,754 |
| set | stable | 100,000 | len | 1 / call | 1 | 96,484 | 11,258 | 96,484 | 11,258 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 411,327 | 323,729 | 411,327 | 323,729 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,337,745 | 3,251,632 | 104,304.53 | 101,613.50 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,886,857 | 3,800,744 | 121,464.28 | 118,773.25 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,127,773,358 | 7,110,931,334 | 71,277.73 | 71,109.31 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 208,968 | 123,355 | 208,968 | 123,355 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 234,754 | 149,141 | 7,336.06 | 4,660.66 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 281,126 | 195,513 | 8,785.19 | 6,109.78 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 234,056 | 148,443 | 7,314.25 | 4,638.84 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 280,703 | 195,090 | 8,771.97 | 6,096.56 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 92,161 | 6,935 | 92,161 | 6,935 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,642,304 | 1,556,325 | 51,322 | 48,635.16 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,342,751 | 3,256,772 | 104,460.97 | 101,774.12 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,906,796,025 | 5,898,356,951 | 59,067.96 | 58,983.57 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,641,682 | 1,555,703 | 51,302.56 | 48,615.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,351,103 | 3,265,124 | 104,721.97 | 102,035.12 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,630,026 | 2,543,913 | 82,188.31 | 79,497.28 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,956,341 | 2,870,228 | 92,385.66 | 89,694.62 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,345,054 | 146,259,441 | 1,463.45 | 1,462.59 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 222,190 | 136,577 | 6,943.44 | 4,268.03 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 273,981 | 188,368 | 8,561.91 | 5,886.50 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 9,337,956,914 | 9,337,868,793 | 93,379.57 | 93,378.69 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,714,980,190 | 11,698,102,042 | 58,574.90 | 58,490.51 |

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
- Archived raw-file SHA-256: `0fd0156edd0d49546a880c5d2bc56576844e7da5ae2b7353e49dc6e958b297b9` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,027,936 | `9708cb5208add1e10f84ce2330f29ddd3b9af588086a57e7dc4dc5c970fb3f7c` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,027,981 | `8074e1ef3eb7689e96d64bd32e25343ccd9642e4590b3e8f85aaeb50665351bb` |
| [blob-retained](artifacts/blob-retained.wasm) | 981,119 | `cfa023c15bda0b57e8d5bd1fce465d67a7c9a6c1c89d8be0974551ffbe1d7802` |
| [blob-stable](artifacts/blob-stable.wasm) | 981,143 | `f5a8a3a056461c03e48cbe8777e1287000bf05d93b0571bfbab4896ed7ad9f0e` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,026,209 | `dd96c3f56b912b18d5fa70c68ed64fa841a1145eab13a1f83a03e21e741b63cd` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,026,262 | `101dfe6f4d08920c71f0336981215615565552cf7f24af51cd4bcbdb8313349b` |
| [cell-retained](artifacts/cell-retained.wasm) | 980,071 | `dfc439dee91de6a1090bc855920fdcf58ee587def6e592c7f3331cf19e0a2a73` |
| [cell-stable](artifacts/cell-stable.wasm) | 980,116 | `7f7e15f8d4656efde42f1700bcdd7278814eaf6ff73fac999bd14e2923ce2c3d` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,027,704 | `87406ba9f598cece639e2c4415cc981f324120d30098e647149d453819071054` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,027,749 | `2e2b67c0bbd6b526223b042f934fb5330403fff36cd01aee625abcca7bc9f900` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,081,651 | `fbaffb00d3ef998257cba6dea9a77ea6cb9723586a3215a8a9a5f8229f96084f` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,081,704 | `a3f2467f66f306e01e90f2adb2411181e5427f68803703522f9cc94eab8ed1c7` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,063,061 | `a7676e731537c6c75c2652b3b5b1ea3916adc759735207f53b173558bbb5e962` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,063,114 | `21d91787dd813712b450cb427ea16190dc5831c9f09adf671f11451ab0983cf8` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,024,450 | `012d2c4266b5eecd1c9c3719e707cbdb140068901933725f41df79e9b096105a` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,024,495 | `8fc9b7151aec7952875c487658176b0daea2fe904aaf81acf43e8df43b8e49d5` |
| [map-retained](artifacts/map-retained.wasm) | 1,245,153 | `2c5b876ac0c8d980ab72fb5e5c35618d5f5148a9abfb6cc47f0e292bd9ebef2c` |
| [map-stable](artifacts/map-stable.wasm) | 1,244,167 | `f8acefd4b03ab4a37c3392cb8ccc7b74579a3d519a82b0a004a68c154e7f2487` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,083,274 | `a6a0146e98f76ce52351c6bef34f8490f407334b92e932350a1d389ad0d13bf2` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,083,329 | `55fb3617f06ddb38c98e3b13a8475e737a3c175d0b9ea13327008ab62b85526d` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,078,140 | `605bd7fc8cc5b39bbd3cb8e6fa5ba14715837232a57d4181966c200feaf21a39` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,078,193 | `29d672119a41b6194f98ae906dd07f1df45f30514a696efd2c9e540c69a23d8d` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,006,935 | `e29454eabbb445a99edf691273cf46c800b012a183184fa626bdf512be670c3f` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,006,959 | `c0ebceb8afb026bbcae2f1ccae537ac911efe982a5a72705a56d5e7138d3eb1e` |
| [set-retained](artifacts/set-retained.wasm) | 1,170,142 | `9aadbd4e0e8dada25cf4864bf40a8c597fd9818cfc605d0f38a79cdaf48ef7ee` |
| [set-stable](artifacts/set-stable.wasm) | 1,170,214 | `dd758c73a55a9de6949519df78d2985d8f812d950006c7af6f4bb394ae11d7bb` |
