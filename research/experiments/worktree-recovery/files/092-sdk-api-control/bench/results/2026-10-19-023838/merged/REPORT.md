# cdk-rsx collection API benchmark — 2026-10-19 02:44:30 UTC

Focused configuration (complete for the selected cases): 1,024 cases, 1,024 verified samples, 1,026 measured canister messages; 1 trial(s) per case. Sizes: 100. Placements: retained, stable.
Actual artifact targets: wasm64.

Raw verified outputs and per-message snapshots: [api.json.gz](api.json.gz). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message component counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

## Measurement boundaries

Whole instructions observe the original generated endpoint through return, including decode/reply/cleanup and small observer/precharged-tail overhead, excluding scheduler-only round accounting. Body includes root scope admission/finalization; inner includes module field access, dispatch and output consumption. Body/inner exclude Candid. Cycles are separately observed, never converted to instructions. Read workloads use updates.

Whole-endpoint and cycle columns report arithmetic means of case totals across trials; body/inner profiles retain their medians. Per-unit normalization uses the declared number of operations, not the message count. Operations that stream or clear in several bounded messages sum those measured messages. Setup, verification and the separately reported no-op are outside the timed sequence. Multi-message API cases run without diagnostic calls; their per-step memory comes from a separate replay with matching outputs and final memory. Replay body/inner differences remain in raw steps and are not silently substituted into measured totals. Multi-message population uses the same separate replay; all measured population chunks are uninterrupted. `populate` measures construction of the initial population; it does not imply separate timing of every constructor. The raw run records its setup and output checks. Cell and Blob sizes denote bytes; Bloom filter sizes denote configured capacity; other collection sizes denote entries unless the case unit says otherwise. Bloom filters have no exact cardinality: `state.entries` is null, never a capacity or insertion count disguised as cardinality.

Wasm/stable figures are committed IC capacities. Store counters are separately named and may overlap; do not add allocated, reserved and pooled bytes. Net means after minus before, including negative changes. The maximum observed committed snapshot samples message boundaries; it is **not an intra-call memory peak**. Allocation traffic, temporary peak heap and dirty pages are **unavailable** unless explicitly recorded by the runner. No absent metric is zero-filled. One trial supplies no repeatability evidence; repeated deterministic trials do not cover other payload types or key distributions.

This is the current RSX API suite. It does not establish a comparison with mo:fast or upstream stable structures; such comparisons require matched workloads and recorded reference runs.

All canonical workloads use module-owned persistent memory and ordinary scoped field access. Fixture composition changed from historical direct collection bindings; body deltas are not isolated algorithm changes.

**New collection trace:** hash-map/hash-set/radix-map/bloom-filter use shuffled integer ordinals 0..size; map values equal keys, radix keys are BE8; differs from BTreeMap full-width alternating-key trace

**Radix auxiliary corpus:** corpus32_* uses a fixed separate 32-key long-prefix/branching/binary-key corpus; size remains the main numeric population, not the auxiliary corpus size

**Hash partition probe:** insert_partition_boundary_probe inserts key100123 at every size; historical baseline16 leaf-partition probe, not a selected32 split-boundary guarantee

## Instructions

Whole columns include the generated wrapper, response and cleanup plus the small observer overhead; scheduler-only round accounting is excluded. Cycles are separate observed interval debits, never converted to instructions or reduced by a no-op subtraction. Body/inner columns are profiling totals; `/unit` uses the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Whole mean | Whole/unit | Cycle debit mean | Body median | Inner median | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 1,211,580 | 37,861.88 | 9,559,160 | 352,860 | 267,324 | 11,026.88 | 8,353.88 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 1,016,066 | 1,016,066 | 8,670,132 | 179,312 | 93,776 | 179,312 | 93,776 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 848,847 | 848,847 | 8,335,694 | 12,652 | 8,503 | 12,652 | 8,503 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,029,068 | 32,158.38 | 9,188,136 | 170,018 | 166,011 | 5,313.06 | 5,187.84 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 931,277 | 931,277 | 8,494,554 | 94,580 | 90,431 | 94,580 | 90,431 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 849,116 | 849,116 | 8,330,232 | 12,880 | 8,731 | 12,880 | 8,731 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 847,847 | 847,847 | 8,321,694 | 12,645 | 8,496 | 12,645 | 8,496 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 944,439 | 18,518.41 | 8,530,878 | 107,647 | 103,498 | 2,110.73 | 2,029.37 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 954,315 | 9,543.15 | 8,550,630 | 117,523 | 113,374 | 1,175.23 | 1,133.74 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 944,432 | 18,518.27 | 8,530,864 | 107,640 | 103,491 | 2,110.59 | 2,029.24 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 954,308 | 9,543.08 | 8,550,616 | 117,516 | 113,367 | 1,175.16 | 1,133.67 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 945,996 | 18,548.94 | 8,535,992 | 107,669 | 103,520 | 2,111.16 | 2,029.80 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 955,411 | 9,554.11 | 8,554,822 | 117,545 | 113,396 | 1,175.45 | 1,133.96 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 928,596 | 928,596 | 8,485,192 | 93,466 | 89,317 | 93,466 | 89,317 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,665 | 29,302.03 | 8,503,330 | 102,535 | 98,386 | 3,204.22 | 3,074.56 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 950,091 | 9,500.91 | 8,518,182 | 115,935 | 111,786 | 1,159.35 | 1,117.86 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 936,305 | 29,259.53 | 8,490,610 | 102,149 | 98,000 | 3,192.16 | 3,062.50 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 956,563 | 29,892.59 | 8,551,126 | 99,530 | 95,402 | 3,110.31 | 2,981.31 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 930,558 | 930,558 | 8,499,116 | 94,363 | 90,214 | 94,363 | 90,214 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 930,990 | 930,990 | 8,499,980 | 94,189 | 90,040 | 94,189 | 90,040 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 951,610 | 9,516.10 | 8,531,220 | 115,510 | 111,361 | 1,155.10 | 1,113.61 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 937,100 | 29,284.38 | 8,510,200 | 101,894 | 97,745 | 3,184.19 | 3,054.53 |
| append-log | retained | 100 | len | 1 / call | 1 | 847,761 | 847,761 | 8,311,522 | 12,654 | 8,505 | 12,654 | 8,505 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 848,828 | 848,828 | 8,333,656 | 12,652 | 8,503 | 12,652 | 8,503 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 1,671,143 | 16,711.43 | 11,574,286 | 757,917 | 672,785 | 7,579.17 | 6,727.85 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 1,062,280 | 10,622.80 | 8,758,560 | 225,058 | 139,522 | 2,250.58 | 1,395.22 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 1,028,097 | 32,128.03 | 8,690,194 | 190,875 | 105,339 | 5,964.84 | 3,291.84 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 932,104 | 932,104 | 8,498,208 | 94,882 | 9,346 | 94,882 | 9,346 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 1,015,957 | 1,015,957 | 8,665,914 | 178,735 | 93,199 | 178,735 | 93,199 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 847,370 | 847,370 | 8,322,740 | 12,240 | 8,091 | 12,240 | 8,091 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 955,642 | 29,863.81 | 8,539,284 | 99,163 | 95,035 | 3,098.84 | 2,969.84 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 936,818 | 117,102.25 | 8,501,636 | 95,838 | 91,689 | 11,979.75 | 11,461.12 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 1,355,746 | 42,367.06 | 9,847,492 | 497,026 | 411,159 | 15,532.06 | 12,848.72 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 1,176,435 | 1,176,435 | 8,990,870 | 339,566 | 253,820 | 339,566 | 253,820 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 849,457 | 849,457 | 8,336,914 | 13,147 | 8,788 | 13,147 | 8,788 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,027,592 | 32,112.25 | 9,185,184 | 168,542 | 164,204 | 5,266.94 | 5,131.38 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 931,809 | 931,809 | 8,495,618 | 94,997 | 90,638 | 94,997 | 90,638 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 849,726 | 849,726 | 8,331,452 | 13,375 | 9,016 | 13,375 | 9,016 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 848,457 | 848,457 | 8,322,914 | 13,140 | 8,781 | 13,140 | 8,781 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 944,521 | 18,520.02 | 8,531,042 | 107,614 | 103,255 | 2,110.08 | 2,024.61 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 954,221 | 9,542.21 | 8,550,442 | 117,314 | 112,955 | 1,173.14 | 1,129.55 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 944,514 | 18,519.88 | 8,531,028 | 107,607 | 103,248 | 2,109.94 | 2,024.47 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 954,214 | 9,542.14 | 8,550,428 | 117,307 | 112,948 | 1,173.07 | 1,129.48 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 946,078 | 18,550.55 | 8,536,156 | 107,636 | 103,277 | 2,110.51 | 2,025.04 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 955,317 | 9,553.17 | 8,554,634 | 117,336 | 112,977 | 1,173.36 | 1,129.77 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 929,124 | 929,124 | 8,486,248 | 93,994 | 89,514 | 93,994 | 89,514 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,841 | 29,307.53 | 8,503,682 | 102,711 | 98,231 | 3,209.72 | 3,069.72 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 950,003 | 9,500.03 | 8,518,006 | 115,847 | 111,367 | 1,158.47 | 1,113.67 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 936,569 | 29,267.78 | 8,491,138 | 102,413 | 97,933 | 3,200.41 | 3,060.41 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 958,293 | 29,946.66 | 8,554,586 | 101,260 | 96,801 | 3,164.38 | 3,025.03 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 930,992 | 930,992 | 8,499,984 | 94,682 | 90,323 | 94,682 | 90,323 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 931,208 | 931,208 | 8,500,416 | 94,528 | 90,048 | 94,528 | 90,048 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 951,516 | 9,515.16 | 8,531,032 | 115,301 | 110,942 | 1,153.01 | 1,109.42 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 937,276 | 29,289.88 | 8,510,552 | 102,070 | 97,590 | 3,189.69 | 3,049.69 |
| append-log | stable | 100 | len | 1 / call | 1 | 848,371 | 848,371 | 8,312,742 | 13,149 | 8,790 | 13,149 | 8,790 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 849,438 | 849,438 | 8,334,876 | 13,147 | 8,788 | 13,147 | 8,788 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 1,767,253 | 17,672.53 | 11,766,506 | 854,027 | 768,537 | 8,540.27 | 7,685.37 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 1,216,438 | 12,164.38 | 9,066,876 | 379,101 | 293,355 | 3,791.01 | 2,933.55 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 1,186,986 | 37,093.31 | 9,007,972 | 349,649 | 263,903 | 10,926.53 | 8,246.97 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 932,901 | 932,901 | 8,499,802 | 95,564 | 9,818 | 95,564 | 9,818 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 1,176,529 | 1,176,529 | 8,987,058 | 339,192 | 253,446 | 339,192 | 253,446 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 847,986 | 847,986 | 8,323,972 | 12,856 | 8,376 | 12,856 | 8,376 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 957,372 | 29,917.88 | 8,542,744 | 100,893 | 96,434 | 3,152.91 | 3,013.56 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 937,589 | 117,198.62 | 8,503,178 | 96,439 | 92,101 | 12,054.88 | 11,512.62 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 1,017,493 | 1,017,493 | 8,658,986 | 185,074 | 99,849 | 185,074 | 99,849 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 2,715,993 | 169.75 | 44,057,986 | 395,646 | 310,421 | 24.73 | 19.40 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 924,225 | 924,225 | 8,470,450 | 92,719 | 7,900 | 92,719 | 7,900 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 846,971 | 846,971 | 8,329,942 | 12,232 | 8,179 | 12,232 | 8,179 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 944,156 | 9,441.56 | 8,526,312 | 119,158 | 114,836 | 1,191.58 | 1,148.36 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 932,252 | 9,322.52 | 8,502,504 | 107,254 | 102,932 | 1,072.54 | 1,029.32 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 927,883 | 14,498.17 | 8,493,766 | 102,885 | 98,688 | 1,607.58 | 1,542 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 838,428 | 838,428 | 8,324,856 | 13,665 | 9,612 | 13,665 | 9,612 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 928,242 | 18,564.84 | 8,504,484 | 103,479 | 99,282 | 2,069.58 | 1,985.64 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 837,332 | 837,332 | 8,320,664 | 12,594 | 8,541 | 12,594 | 8,541 |
| blob | retained | 100 | finish | 1 / call | 1 | 1,006,157 | 1,006,157 | 8,634,314 | 174,651 | 89,832 | 174,651 | 89,832 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 916,511 | 916,511 | 8,455,022 | 92,683 | 7,864 | 92,683 | 7,864 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 837,213 | 837,213 | 8,300,426 | 12,498 | 8,445 | 12,498 | 8,445 |
| blob | retained | 100 | len | 1 / call | 1 | 837,126 | 837,126 | 8,290,252 | 12,506 | 8,453 | 12,506 | 8,453 |
| blob | retained | 100 | populate | 100 / byte | 1 | 1,240,306 | 12,403.06 | 9,326,612 | 391,516 | 306,216 | 3,915.16 | 3,062.16 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 926,185 | 57,886.56 | 8,482,370 | 102,281 | 98,084 | 6,392.56 | 6,130.25 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 836,717 | 836,717 | 8,303,434 | 12,813 | 8,760 | 12,813 | 8,760 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 926,740 | 14,480.31 | 8,483,480 | 102,836 | 98,639 | 1,606.81 | 1,541.23 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 927,189 | 9,271.89 | 8,484,378 | 103,285 | 99,088 | 1,032.85 | 990.88 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 926,563 | 18,531.26 | 8,483,126 | 102,659 | 98,462 | 2,053.18 | 1,969.24 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 838,100 | 838,100 | 8,320,200 | 13,492 | 9,439 | 13,492 | 9,439 |
| blob | retained | 100 | stats | 1 / call | 1 | 839,361 | 839,361 | 8,298,722 | 12,431 | 8,378 | 12,431 | 8,378 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 1,175,134 | 1,175,134 | 8,974,268 | 342,715 | 257,160 | 342,715 | 257,160 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 2,872,305 | 179.52 | 44,370,610 | 551,958 | 466,403 | 34.50 | 29.15 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 925,098 | 925,098 | 8,472,196 | 93,592 | 8,422 | 93,592 | 8,422 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 847,826 | 847,826 | 8,331,652 | 12,831 | 8,554 | 12,831 | 8,554 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 941,987 | 9,419.87 | 8,521,974 | 116,989 | 112,195 | 1,169.89 | 1,121.95 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 930,083 | 9,300.83 | 8,498,166 | 105,085 | 100,291 | 1,050.85 | 1,002.91 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 926,080 | 14,470 | 8,490,160 | 101,082 | 96,288 | 1,579.41 | 1,504.50 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 839,333 | 839,333 | 8,326,666 | 14,570 | 10,172 | 14,570 | 10,172 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 926,332 | 18,526.64 | 8,500,664 | 101,569 | 96,775 | 2,031.38 | 1,935.50 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 838,251 | 838,251 | 8,322,502 | 13,257 | 8,980 | 13,257 | 8,980 |
| blob | stable | 100 | finish | 1 / call | 1 | 1,006,996 | 1,006,996 | 8,635,992 | 175,490 | 90,320 | 175,490 | 90,320 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 917,384 | 917,384 | 8,456,768 | 93,556 | 8,386 | 93,556 | 8,386 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 838,132 | 838,132 | 8,302,264 | 13,161 | 8,884 | 13,161 | 8,884 |
| blob | stable | 100 | len | 1 / call | 1 | 838,045 | 838,045 | 8,292,090 | 13,169 | 8,892 | 13,169 | 8,892 |
| blob | stable | 100 | populate | 100 / byte | 1 | 1,225,295 | 12,252.95 | 9,296,590 | 376,505 | 290,848 | 3,765.05 | 2,908.48 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 924,522 | 57,782.62 | 8,479,044 | 100,618 | 95,735 | 6,288.62 | 5,983.44 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 837,703 | 837,703 | 8,305,406 | 13,799 | 9,401 | 13,799 | 9,401 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 924,970 | 14,452.66 | 8,479,940 | 101,066 | 96,168 | 1,579.16 | 1,502.62 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 925,426 | 9,254.26 | 8,480,852 | 101,522 | 96,624 | 1,015.22 | 966.24 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 924,900 | 18,498 | 8,479,800 | 100,996 | 96,113 | 2,019.92 | 1,922.26 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 839,114 | 839,114 | 8,322,228 | 14,357 | 10,080 | 14,357 | 10,080 |
| blob | stable | 100 | stats | 1 / call | 1 | 840,280 | 840,280 | 8,300,560 | 13,094 | 8,817 | 13,094 | 8,817 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 847,622 | 847,622 | 8,321,244 | 12,540 | 8,412 | 12,540 | 8,412 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 1,009,464 | 1,009,464 | 8,638,928 | 175,288 | 90,126 | 175,288 | 90,126 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 1,042,421 | 32,575.66 | 9,224,842 | 183,552 | 179,280 | 5,736 | 5,602.50 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 935,142 | 935,142 | 8,512,284 | 98,470 | 94,198 | 98,470 | 94,198 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 1,029,881 | 32,183.78 | 9,199,762 | 171,012 | 166,740 | 5,344.12 | 5,210.62 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 13,412,148 | 3,274.45 | 98,990,296 | 9,473,695 | 9,469,172 | 2,312.91 | 2,311.81 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 934,758 | 934,758 | 8,511,516 | 98,086 | 93,814 | 98,086 | 93,814 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 1,015,991 | 31,749.72 | 9,167,982 | 177,350 | 91,782 | 5,542.19 | 2,868.19 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 1,182,647 | 36,957.72 | 9,501,294 | 344,006 | 258,438 | 10,750.19 | 8,076.19 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 850,878 | 850,878 | 8,319,756 | 12,689 | 8,561 | 12,689 | 8,561 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 1,006,314 | 1,006,314 | 8,650,628 | 182,734 | 97,166 | 182,734 | 97,166 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 936,648 | 936,648 | 8,511,296 | 100,014 | 14,446 | 100,014 | 14,446 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 1,019,356 | 1,019,356 | 8,676,712 | 182,722 | 97,154 | 182,722 | 97,154 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 835,525 | 835,525 | 8,297,050 | 12,535 | 8,407 | 12,535 | 8,407 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 847,617 | 847,617 | 8,321,234 | 12,535 | 8,407 | 12,535 | 8,407 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 1,099,175 | 1,099,175 | 8,826,350 | 263,195 | 176,548 | 263,195 | 176,548 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 1,662,446 | 16,624.46 | 11,556,892 | 748,545 | 663,162 | 7,485.45 | 6,631.62 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 1,099,310 | 1,099,310 | 8,830,620 | 263,292 | 176,645 | 263,292 | 176,645 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 848,557 | 848,557 | 8,323,114 | 13,219 | 8,867 | 13,219 | 8,867 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 1,010,383 | 1,010,383 | 8,640,766 | 176,207 | 90,694 | 176,207 | 90,694 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 1,034,794 | 32,337.31 | 9,209,588 | 175,683 | 170,945 | 5,490.09 | 5,342.03 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 933,698 | 933,698 | 8,509,396 | 96,770 | 92,022 | 96,770 | 92,022 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 1,022,254 | 31,945.44 | 9,184,508 | 163,143 | 158,405 | 5,098.22 | 4,950.16 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 12,725,405 | 3,106.79 | 97,616,810 | 8,786,952 | 8,782,083 | 2,145.25 | 2,144.06 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 933,314 | 933,314 | 8,508,628 | 96,386 | 91,638 | 96,386 | 91,638 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 1,088,911 | 34,028.47 | 9,313,822 | 250,013 | 164,255 | 7,812.91 | 5,132.97 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 1,324,687 | 41,396.47 | 9,785,374 | 485,789 | 400,031 | 15,180.91 | 12,500.97 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 851,597 | 851,597 | 8,321,194 | 13,274 | 8,922 | 13,274 | 8,922 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 1,164,195 | 1,164,195 | 8,966,390 | 340,358 | 254,600 | 340,358 | 254,600 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 1,014,869 | 1,014,869 | 8,667,738 | 177,978 | 92,220 | 177,978 | 92,220 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 1,177,237 | 1,177,237 | 8,992,474 | 340,346 | 254,588 | 340,346 | 254,588 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 836,460 | 836,460 | 8,298,920 | 13,214 | 8,862 | 13,214 | 8,862 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 848,552 | 848,552 | 8,323,104 | 13,214 | 8,862 | 13,214 | 8,862 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 1,244,228 | 1,244,228 | 9,116,456 | 408,012 | 321,213 | 408,012 | 321,213 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 1,761,224 | 17,612.24 | 11,754,448 | 847,323 | 761,572 | 8,473.23 | 7,615.72 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 1,244,363 | 1,244,363 | 9,120,726 | 408,109 | 321,310 | 408,109 | 321,310 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 1,019,507 | 10,195.07 | 8,659,014 | 186,812 | 101,184 | 1,868.12 | 1,011.84 |
| cell | retained | 100 | get | 100 / byte | 1 | 931,169 | 9,311.69 | 8,478,338 | 99,398 | 95,123 | 993.98 | 951.23 |
| cell | retained | 100 | populate | 1 / set | 1 | 1,040,121 | 1,040,121 | 8,728,242 | 193,900 | 108,610 | 193,900 | 108,610 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 1,037,122 | 1,037,122 | 9,028,244 | 188,410 | 102,782 | 188,410 | 102,782 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 1,031,430 | 1,031,430 | 8,886,860 | 187,438 | 101,810 | 187,438 | 101,810 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 1,013,890 | 1,013,890 | 8,643,780 | 182,968 | 97,746 | 182,968 | 97,746 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 1,032,299 | 1,032,299 | 9,010,598 | 184,505 | 98,877 | 184,505 | 98,877 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 1,026,119 | 1,026,119 | 8,868,238 | 183,319 | 97,691 | 183,319 | 97,691 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 1,021,414 | 1,021,414 | 8,758,828 | 184,076 | 98,448 | 184,076 | 98,448 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 1,179,073 | 11,790.73 | 8,978,146 | 346,237 | 260,179 | 3,462.37 | 2,601.79 |
| cell | stable | 100 | get | 100 / byte | 1 | 930,537 | 9,305.37 | 8,477,074 | 98,631 | 93,880 | 986.31 | 938.80 |
| cell | stable | 100 | populate | 1 / set | 1 | 1,194,820 | 1,194,820 | 9,037,640 | 348,599 | 262,731 | 348,599 | 262,731 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 1,196,892 | 1,196,892 | 9,347,784 | 348,032 | 261,974 | 348,032 | 261,974 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 1,190,794 | 1,190,794 | 9,205,588 | 346,767 | 260,709 | 346,767 | 260,709 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 1,175,289 | 1,175,289 | 8,966,578 | 344,367 | 258,794 | 344,367 | 258,794 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 1,190,002 | 1,190,002 | 9,326,004 | 342,208 | 256,135 | 342,208 | 256,135 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 1,184,057 | 1,184,057 | 9,184,114 | 341,257 | 255,184 | 341,257 | 255,184 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 1,179,244 | 1,179,244 | 9,074,488 | 341,906 | 255,833 | 341,906 | 255,833 |
| deque | retained | 100 | back | 1 / entry | 1 | 929,177 | 929,177 | 8,476,354 | 94,051 | 89,902 | 94,051 | 89,902 |
| deque | retained | 100 | front | 1 / entry | 1 | 929,170 | 929,170 | 8,478,340 | 94,025 | 89,876 | 94,025 | 89,876 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,028,118 | 32,128.69 | 9,186,236 | 169,068 | 165,061 | 5,283.38 | 5,158.16 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 931,257 | 931,257 | 8,494,514 | 94,560 | 90,411 | 94,560 | 90,411 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 849,079 | 849,079 | 8,330,158 | 12,843 | 8,694 | 12,843 | 8,694 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 847,822 | 847,822 | 8,321,644 | 12,620 | 8,471 | 12,620 | 8,471 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 944,486 | 18,519.33 | 8,530,972 | 107,694 | 103,545 | 2,111.65 | 2,030.29 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 954,362 | 9,543.62 | 8,550,724 | 117,570 | 113,421 | 1,175.70 | 1,134.21 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 944,479 | 18,519.20 | 8,530,958 | 107,687 | 103,538 | 2,111.51 | 2,030.16 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 954,355 | 9,543.55 | 8,550,710 | 117,563 | 113,414 | 1,175.63 | 1,134.14 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 946,043 | 18,549.86 | 8,536,086 | 107,716 | 103,567 | 2,112.08 | 2,030.73 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 955,458 | 9,554.58 | 8,554,916 | 117,592 | 113,443 | 1,175.92 | 1,134.43 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 928,645 | 928,645 | 8,485,290 | 93,515 | 89,366 | 93,515 | 89,366 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,716 | 29,303.62 | 8,503,432 | 102,586 | 98,437 | 3,205.81 | 3,076.16 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 950,174 | 9,501.74 | 8,518,348 | 116,018 | 111,869 | 1,160.18 | 1,118.69 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 936,388 | 29,262.12 | 8,490,776 | 102,232 | 98,083 | 3,194.75 | 3,065.09 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 956,598 | 29,893.69 | 8,551,196 | 99,565 | 95,437 | 3,111.41 | 2,982.41 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 930,588 | 930,588 | 8,499,176 | 94,393 | 90,244 | 94,393 | 90,244 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 931,020 | 931,020 | 8,500,040 | 94,219 | 90,070 | 94,219 | 90,070 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 951,659 | 9,516.59 | 8,531,318 | 115,559 | 111,410 | 1,155.59 | 1,114.10 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 937,131 | 29,285.34 | 8,510,262 | 101,925 | 97,776 | 3,185.16 | 3,055.50 |
| deque | retained | 100 | len | 1 / call | 1 | 847,734 | 847,734 | 8,311,468 | 12,627 | 8,478 | 12,627 | 8,478 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 1,189,464 | 37,170.75 | 9,004,928 | 334,544 | 249,060 | 10,454.50 | 7,783.12 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 1,013,855 | 1,013,855 | 8,653,710 | 178,653 | 93,169 | 178,653 | 93,169 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 1,200,829 | 37,525.91 | 9,029,658 | 344,737 | 259,253 | 10,773.03 | 8,101.66 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 1,015,106 | 1,015,106 | 8,658,212 | 179,006 | 93,522 | 179,006 | 93,522 |
| deque | retained | 100 | populate | 100 / entry | 1 | 1,587,570 | 15,875.70 | 11,407,140 | 739,236 | 654,161 | 7,392.36 | 6,541.61 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 1,182,489 | 36,952.78 | 9,506,978 | 344,245 | 258,761 | 10,757.66 | 8,086.28 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 1,015,805 | 1,015,805 | 8,675,610 | 178,448 | 92,964 | 178,448 | 92,964 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 1,198,227 | 37,444.59 | 9,540,454 | 359,964 | 274,480 | 11,248.88 | 8,577.50 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 1,016,328 | 1,016,328 | 8,678,656 | 178,952 | 93,468 | 178,952 | 93,468 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 929,143 | 929,143 | 8,486,286 | 94,013 | 89,864 | 94,013 | 89,864 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 956,385 | 29,887.03 | 8,540,770 | 99,906 | 95,778 | 3,122.06 | 2,993.06 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 937,562 | 117,195.25 | 8,503,124 | 96,582 | 92,433 | 12,072.75 | 11,554.12 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 1,061,435 | 10,614.35 | 8,760,870 | 225,240 | 139,756 | 2,252.40 | 1,397.56 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 1,027,022 | 32,094.44 | 8,692,044 | 190,827 | 105,343 | 5,963.34 | 3,291.97 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 1,014,752 | 1,014,752 | 8,667,504 | 178,557 | 93,073 | 178,557 | 93,073 |
| deque | stable | 100 | back | 1 / entry | 1 | 929,797 | 929,797 | 8,477,594 | 94,556 | 90,197 | 94,556 | 90,197 |
| deque | stable | 100 | front | 1 / entry | 1 | 929,790 | 929,790 | 8,479,580 | 94,530 | 90,171 | 94,530 | 90,171 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,026,642 | 32,082.56 | 9,183,284 | 167,592 | 163,254 | 5,237.25 | 5,101.69 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 931,789 | 931,789 | 8,495,578 | 94,977 | 90,618 | 94,977 | 90,618 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 849,689 | 849,689 | 8,331,378 | 13,338 | 8,979 | 13,338 | 8,979 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 848,432 | 848,432 | 8,322,864 | 13,115 | 8,756 | 13,115 | 8,756 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 944,568 | 18,520.94 | 8,531,136 | 107,661 | 103,302 | 2,111 | 2,025.53 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 954,268 | 9,542.68 | 8,550,536 | 117,361 | 113,002 | 1,173.61 | 1,130.02 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 944,561 | 18,520.80 | 8,531,122 | 107,654 | 103,295 | 2,110.86 | 2,025.39 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 954,261 | 9,542.61 | 8,550,522 | 117,354 | 112,995 | 1,173.54 | 1,129.95 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 946,125 | 18,551.47 | 8,536,250 | 107,683 | 103,324 | 2,111.43 | 2,025.96 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 955,364 | 9,553.64 | 8,554,728 | 117,383 | 113,024 | 1,173.83 | 1,130.24 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 929,173 | 929,173 | 8,486,346 | 94,043 | 89,563 | 94,043 | 89,563 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,892 | 29,309.12 | 8,503,784 | 102,762 | 98,282 | 3,211.31 | 3,071.31 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 950,086 | 9,500.86 | 8,518,172 | 115,930 | 111,450 | 1,159.30 | 1,114.50 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 936,652 | 29,270.38 | 8,491,304 | 102,496 | 98,016 | 3,203 | 3,063 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 958,328 | 29,947.75 | 8,554,656 | 101,295 | 96,836 | 3,165.47 | 3,026.12 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 931,022 | 931,022 | 8,500,044 | 94,712 | 90,353 | 94,712 | 90,353 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 931,238 | 931,238 | 8,500,476 | 94,558 | 90,078 | 94,558 | 90,078 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 951,565 | 9,515.65 | 8,531,130 | 115,350 | 110,991 | 1,153.50 | 1,109.91 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 937,307 | 29,290.84 | 8,510,614 | 102,101 | 97,621 | 3,190.66 | 3,050.66 |
| deque | stable | 100 | len | 1 / call | 1 | 848,344 | 848,344 | 8,312,688 | 13,122 | 8,763 | 13,122 | 8,763 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 1,347,086 | 42,096.44 | 9,320,172 | 492,166 | 406,351 | 15,380.19 | 12,698.47 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 1,094,628 | 1,094,628 | 8,815,256 | 259,311 | 173,617 | 259,311 | 173,617 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 1,355,258 | 42,351.81 | 9,338,516 | 499,166 | 413,351 | 15,598.94 | 12,917.22 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 1,175,776 | 1,175,776 | 8,979,552 | 339,561 | 253,867 | 339,561 | 253,867 |
| deque | stable | 100 | populate | 100 / entry | 1 | 1,684,307 | 16,843.07 | 11,600,614 | 835,973 | 750,540 | 8,359.73 | 7,505.40 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 1,327,282 | 41,477.56 | 9,796,564 | 489,038 | 403,223 | 15,282.44 | 12,600.72 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 1,176,180 | 1,176,180 | 8,996,360 | 338,823 | 253,008 | 338,823 | 253,008 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 1,339,827 | 41,869.59 | 9,823,654 | 501,564 | 415,749 | 15,673.88 | 12,992.16 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 1,176,600 | 1,176,600 | 8,999,200 | 339,224 | 253,409 | 339,224 | 253,409 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 929,671 | 929,671 | 8,487,342 | 94,541 | 90,061 | 94,541 | 90,061 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 958,115 | 29,941.09 | 8,544,230 | 101,636 | 97,177 | 3,176.12 | 3,036.78 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 938,333 | 117,291.62 | 8,504,666 | 97,183 | 92,845 | 12,147.88 | 11,605.62 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 1,215,593 | 12,155.93 | 9,069,186 | 379,283 | 293,589 | 3,792.83 | 2,935.89 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 1,185,911 | 37,059.72 | 9,009,822 | 349,601 | 263,907 | 10,925.03 | 8,247.09 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 1,175,324 | 1,175,324 | 8,988,648 | 339,014 | 253,320 | 339,014 | 253,320 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 943,328 | 943,328 | 8,502,656 | 108,341 | 104,069 | 108,341 | 104,069 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 1,073,339 | 1,073,339 | 8,762,678 | 238,352 | 234,080 | 238,352 | 234,080 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 1,073,391 | 1,073,391 | 8,762,782 | 238,404 | 234,132 | 238,404 | 234,132 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 949,862 | 949,862 | 8,515,724 | 114,875 | 110,603 | 114,875 | 110,603 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 1,324,677 | 13,246.77 | 9,269,354 | 489,652 | 404,084 | 4,896.52 | 4,040.84 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,064,530 | 33,266.56 | 8,749,060 | 229,505 | 143,937 | 7,172.03 | 4,498.03 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 936,760 | 936,760 | 8,523,520 | 98,496 | 94,224 | 98,496 | 94,224 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 936,612 | 936,612 | 8,523,224 | 98,348 | 94,076 | 98,348 | 94,076 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 1,073,089 | 10,730.89 | 8,778,178 | 237,920 | 233,648 | 2,379.20 | 2,336.48 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,074,625 | 10,746.25 | 8,785,250 | 239,418 | 235,146 | 2,394.18 | 2,351.46 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 1,020,282 | 1,020,282 | 8,674,564 | 183,686 | 98,118 | 183,686 | 98,118 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 936,669 | 936,669 | 8,507,338 | 100,534 | 14,966 | 100,534 | 14,966 |
| hash-map | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,021,220 | 1,021,220 | 8,692,440 | 182,956 | 97,388 | 182,956 | 97,388 |
| hash-map | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,101,559 | 68,847.44 | 9,093,118 | 264,439 | 178,871 | 16,527.44 | 11,179.44 |
| hash-map | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,189,514 | 37,172.31 | 9,527,028 | 350,363 | 264,795 | 10,948.84 | 8,274.84 |
| hash-map | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,037,746 | 259,436.50 | 8,773,492 | 199,041 | 113,473 | 49,760.25 | 28,368.25 |
| hash-map | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,367,726 | 21,370.72 | 10,395,452 | 524,930 | 439,362 | 8,202.03 | 6,865.03 |
| hash-map | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,213,418 | 37,919.31 | 9,574,836 | 374,267 | 288,699 | 11,695.84 | 9,021.84 |
| hash-map | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 1,022,537 | 1,022,537 | 8,695,074 | 184,273 | 98,705 | 184,273 | 98,705 |
| hash-map | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 1,124,647 | 70,290.44 | 9,139,294 | 287,527 | 201,959 | 17,970.44 | 12,622.44 |
| hash-map | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 1,236,656 | 38,645.50 | 9,621,312 | 397,505 | 311,937 | 12,422.03 | 9,748.03 |
| hash-map | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 1,043,302 | 260,825.50 | 8,784,604 | 204,597 | 119,029 | 51,149.25 | 29,757.25 |
| hash-map | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 1,465,610 | 22,900.16 | 10,591,220 | 622,814 | 537,246 | 9,731.47 | 8,394.47 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,212,264 | 37,883.25 | 9,560,528 | 373,623 | 288,055 | 11,675.72 | 9,001.72 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 952,498 | 952,498 | 8,522,996 | 116,121 | 111,849 | 116,121 | 111,849 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 1,071,861 | 1,071,861 | 8,761,722 | 237,704 | 233,432 | 237,704 | 233,432 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 1,081,403 | 10,814.03 | 8,780,806 | 247,246 | 242,974 | 2,472.46 | 2,429.74 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 1,074,233 | 10,742.33 | 8,774,466 | 240,000 | 235,728 | 2,400 | 2,357.28 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 1,042,011 | 32,562.84 | 9,214,022 | 183,237 | 178,965 | 5,726.16 | 5,592.66 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 935,147 | 935,147 | 8,502,294 | 98,570 | 94,298 | 98,570 | 94,298 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 939,310 | 939,310 | 8,530,620 | 99,656 | 95,384 | 99,656 | 95,384 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 937,536 | 937,536 | 8,527,072 | 99,107 | 94,835 | 99,107 | 94,835 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 1,026,998 | 32,093.69 | 9,183,996 | 183,717 | 179,445 | 5,741.16 | 5,607.66 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 934,517 | 934,517 | 8,501,034 | 98,401 | 94,129 | 98,401 | 94,129 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 1,019,664 | 1,019,664 | 8,677,328 | 183,030 | 97,462 | 183,030 | 97,462 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,259,503 | 39,359.47 | 9,655,006 | 400,672 | 315,104 | 12,521 | 9,847 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 1,020,885 | 1,020,885 | 8,679,770 | 184,251 | 98,683 | 184,251 | 98,683 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,020,981 | 1,020,981 | 8,679,962 | 184,347 | 98,779 | 184,347 | 98,779 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 847,599 | 847,599 | 8,321,198 | 12,517 | 8,389 | 12,517 | 8,389 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 1,073,949 | 10,739.49 | 8,765,898 | 239,792 | 235,520 | 2,397.92 | 2,355.20 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,067,420 | 33,356.88 | 8,766,840 | 173,526 | 169,265 | 5,422.69 | 5,289.53 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 1,072,369 | 10,723.69 | 8,762,738 | 238,212 | 233,940 | 2,382.12 | 2,339.40 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 1,072,949 | 10,729.49 | 8,781,898 | 237,742 | 233,470 | 2,377.42 | 2,334.70 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 847,511 | 847,511 | 8,311,022 | 12,524 | 8,396 | 12,524 | 8,396 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 1,085,519 | 1,085,519 | 8,799,038 | 249,539 | 162,892 | 249,539 | 162,892 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,135,713 | 21,357.13 | 12,503,426 | 1,286,828 | 1,201,447 | 12,868.28 | 12,014.47 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 1,018,130 | 1,018,130 | 8,668,260 | 182,402 | 96,834 | 182,402 | 96,834 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 1,019,351 | 1,019,351 | 8,670,702 | 183,623 | 98,055 | 183,623 | 98,055 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,028,422 | 1,028,422 | 8,694,844 | 191,788 | 106,220 | 191,788 | 106,220 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 940,334 | 940,334 | 8,518,668 | 103,700 | 18,132 | 103,700 | 18,132 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 1,020,348 | 1,020,348 | 8,680,696 | 183,695 | 98,127 | 183,695 | 98,127 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 936,744 | 936,744 | 8,513,488 | 100,552 | 14,984 | 100,552 | 14,984 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 846,053 | 846,053 | 8,316,106 | 11,839 | 7,711 | 11,839 | 7,711 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 1,019,679 | 1,019,679 | 8,673,358 | 183,083 | 97,515 | 183,083 | 97,515 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 1,020,433 | 1,020,433 | 8,674,866 | 184,298 | 98,730 | 184,298 | 98,730 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 1,028,344 | 1,028,344 | 8,690,688 | 191,748 | 106,180 | 191,748 | 106,180 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 939,791 | 939,791 | 8,513,582 | 103,656 | 18,088 | 103,656 | 18,088 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,212,635 | 37,894.84 | 9,569,270 | 373,522 | 287,954 | 11,672.56 | 8,998.56 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,073,828 | 10,738.28 | 8,773,656 | 239,595 | 235,323 | 2,395.95 | 2,353.23 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 1,072,600 | 10,726 | 8,779,200 | 237,412 | 233,140 | 2,374.12 | 2,331.40 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 1,020,331 | 1,020,331 | 8,678,662 | 183,697 | 98,129 | 183,697 | 98,129 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 1,021,544 | 1,021,544 | 8,681,088 | 184,910 | 99,342 | 184,910 | 99,342 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 1,073,605 | 10,736.05 | 8,769,210 | 239,410 | 235,138 | 2,394.10 | 2,351.38 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,074,048 | 10,740.48 | 8,788,096 | 238,803 | 234,531 | 2,388.03 | 2,345.31 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 944,993 | 944,993 | 8,505,986 | 109,750 | 105,258 | 109,750 | 105,258 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 1,087,772 | 1,087,772 | 8,791,544 | 252,529 | 248,037 | 252,529 | 248,037 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 1,087,824 | 1,087,824 | 8,791,648 | 252,581 | 248,089 | 252,581 | 248,089 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 951,944 | 951,944 | 8,519,888 | 116,701 | 112,209 | 116,701 | 112,209 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 1,316,170 | 13,161.70 | 9,252,340 | 480,888 | 395,110 | 4,808.88 | 3,951.10 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,226,029 | 38,313.41 | 9,072,058 | 390,747 | 304,969 | 12,210.84 | 9,530.28 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 938,942 | 938,942 | 8,527,884 | 100,422 | 95,930 | 100,422 | 95,930 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 938,794 | 938,794 | 8,527,588 | 100,274 | 95,782 | 100,274 | 95,782 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 1,087,286 | 10,872.86 | 8,806,572 | 252,117 | 247,504 | 2,521.17 | 2,475.04 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,088,822 | 10,888.22 | 8,813,644 | 253,615 | 249,002 | 2,536.15 | 2,490.02 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 1,181,579 | 1,181,579 | 8,997,158 | 344,726 | 258,948 | 344,726 | 258,948 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 1,018,306 | 1,018,306 | 8,670,612 | 181,914 | 96,136 | 181,914 | 96,136 |
| hash-map | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,182,517 | 1,182,517 | 9,015,034 | 343,996 | 258,218 | 343,996 | 258,218 |
| hash-map | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,282,761 | 80,172.56 | 9,455,522 | 445,384 | 359,606 | 27,836.50 | 22,475.38 |
| hash-map | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,391,948 | 43,498.38 | 9,931,896 | 552,540 | 466,762 | 17,266.88 | 14,586.31 |
| hash-map | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,203,024 | 300,756 | 9,104,048 | 364,062 | 278,284 | 91,015.50 | 69,571 |
| hash-map | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,612,624 | 25,197.25 | 10,885,248 | 769,571 | 683,793 | 12,024.55 | 10,684.27 |
| hash-map | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,410,956 | 44,092.38 | 9,969,912 | 571,548 | 485,770 | 17,860.88 | 15,180.31 |
| hash-map | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 1,183,528 | 1,183,528 | 9,017,056 | 345,007 | 259,229 | 345,007 | 259,229 |
| hash-map | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 1,300,953 | 81,309.56 | 9,491,906 | 463,576 | 377,798 | 28,973.50 | 23,612.38 |
| hash-map | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 1,429,724 | 44,678.88 | 10,007,448 | 590,316 | 504,538 | 18,447.38 | 15,766.81 |
| hash-map | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 1,207,356 | 301,839 | 9,112,712 | 368,394 | 282,616 | 92,098.50 | 70,654 |
| hash-map | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 1,691,776 | 26,434 | 11,043,552 | 848,723 | 762,945 | 13,261.30 | 11,921.02 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,409,802 | 44,056.31 | 9,955,604 | 570,904 | 485,126 | 17,840.75 | 15,160.19 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 954,580 | 954,580 | 8,527,160 | 117,947 | 113,455 | 117,947 | 113,455 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 1,086,058 | 1,086,058 | 8,790,116 | 251,901 | 247,288 | 251,901 | 247,288 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 1,095,600 | 10,956 | 8,809,200 | 261,443 | 256,830 | 2,614.43 | 2,568.30 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 1,088,430 | 10,884.30 | 8,802,860 | 254,197 | 249,584 | 2,541.97 | 2,495.84 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 1,095,527 | 34,235.22 | 9,321,054 | 236,737 | 232,014 | 7,398.03 | 7,250.44 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 937,329 | 937,329 | 8,506,658 | 100,496 | 96,004 | 100,496 | 96,004 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 941,492 | 941,492 | 8,534,984 | 101,582 | 97,090 | 101,582 | 97,090 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 939,718 | 939,718 | 8,531,436 | 101,033 | 96,541 | 101,033 | 96,541 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 1,080,514 | 33,766.06 | 9,291,028 | 237,217 | 232,494 | 7,413.03 | 7,265.44 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 936,699 | 936,699 | 8,505,398 | 100,327 | 95,835 | 100,327 | 95,835 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,180,961 | 1,180,961 | 8,999,922 | 344,070 | 258,292 | 344,070 | 258,292 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,452,484 | 45,390.12 | 10,040,968 | 593,396 | 507,639 | 18,543.62 | 15,863.72 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 1,181,876 | 1,181,876 | 9,001,752 | 344,985 | 259,207 | 344,985 | 259,207 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,181,972 | 1,181,972 | 9,001,944 | 345,081 | 259,303 | 345,081 | 259,303 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 848,534 | 848,534 | 8,323,068 | 13,196 | 8,844 | 13,196 | 8,844 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 1,088,146 | 10,881.46 | 8,794,292 | 253,989 | 249,376 | 2,539.89 | 2,493.76 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,073,991 | 33,562.22 | 8,779,982 | 179,720 | 175,107 | 5,616.25 | 5,472.09 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 1,086,566 | 10,865.66 | 8,791,132 | 252,409 | 247,796 | 2,524.09 | 2,477.96 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 1,087,146 | 10,871.46 | 8,810,292 | 251,939 | 247,326 | 2,519.39 | 2,473.26 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 848,446 | 848,446 | 8,312,892 | 13,203 | 8,851 | 13,203 | 8,851 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 1,239,500 | 1,239,500 | 9,107,000 | 403,284 | 316,485 | 403,284 | 316,485 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,173,198 | 21,731.98 | 12,578,396 | 1,324,313 | 1,238,460 | 13,243.13 | 12,384.60 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 1,179,200 | 1,179,200 | 8,990,400 | 343,472 | 257,563 | 343,472 | 257,563 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 1,180,115 | 1,180,115 | 8,992,230 | 344,387 | 258,478 | 344,387 | 258,478 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,189,644 | 1,189,644 | 9,017,288 | 352,753 | 266,975 | 352,753 | 266,975 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 1,022,193 | 1,022,193 | 8,682,386 | 185,302 | 99,524 | 185,302 | 99,524 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 1,181,645 | 1,181,645 | 9,003,290 | 344,735 | 258,957 | 344,735 | 258,957 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 1,018,381 | 1,018,381 | 8,676,762 | 181,932 | 96,154 | 181,932 | 96,154 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 846,752 | 846,752 | 8,317,504 | 12,538 | 8,065 | 12,538 | 8,065 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 1,180,976 | 1,180,976 | 8,995,952 | 344,123 | 258,345 | 344,123 | 258,345 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 1,181,424 | 1,181,424 | 8,996,848 | 345,032 | 259,254 | 345,032 | 259,254 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 1,189,566 | 1,189,566 | 9,013,132 | 352,713 | 266,935 | 352,713 | 266,935 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 1,021,650 | 1,021,650 | 8,677,300 | 185,258 | 99,480 | 185,258 | 99,480 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,410,173 | 44,067.91 | 9,964,346 | 570,803 | 485,025 | 17,837.59 | 15,157.03 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,088,025 | 10,880.25 | 8,802,050 | 253,792 | 249,179 | 2,537.92 | 2,491.79 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 1,086,797 | 10,867.97 | 8,807,594 | 251,609 | 246,996 | 2,516.09 | 2,469.96 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 1,181,628 | 1,181,628 | 9,001,256 | 344,737 | 258,959 | 344,737 | 258,959 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 1,182,535 | 1,182,535 | 9,003,070 | 345,644 | 259,866 | 345,644 | 259,866 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 1,087,802 | 10,878.02 | 8,797,604 | 253,607 | 248,994 | 2,536.07 | 2,489.94 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,088,245 | 10,882.45 | 8,816,490 | 253,000 | 248,387 | 2,530 | 2,483.87 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 943,272 | 943,272 | 8,502,544 | 108,285 | 104,013 | 108,285 | 104,013 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 1,065,181 | 1,065,181 | 8,746,362 | 230,194 | 225,922 | 230,194 | 225,922 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 1,065,223 | 1,065,223 | 8,746,446 | 230,236 | 225,964 | 230,236 | 225,964 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 949,470 | 949,470 | 8,514,940 | 114,483 | 110,211 | 114,483 | 110,211 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 1,324,701 | 13,247.01 | 9,269,402 | 489,676 | 404,108 | 4,896.76 | 4,041.08 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,064,554 | 33,267.31 | 8,749,108 | 229,529 | 143,961 | 7,172.78 | 4,498.78 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 1,039,522 | 32,485.06 | 9,219,044 | 180,653 | 176,381 | 5,645.41 | 5,511.91 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 935,188 | 935,188 | 8,512,376 | 98,516 | 94,244 | 98,516 | 94,244 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 1,040,674 | 32,521.06 | 9,221,348 | 181,805 | 177,533 | 5,681.41 | 5,547.91 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 935,040 | 935,040 | 8,512,080 | 98,368 | 94,096 | 98,368 | 94,096 |
| hash-set | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 938,501 | 938,501 | 8,527,002 | 100,237 | 14,669 | 100,237 | 14,669 |
| hash-set | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 977,263 | 61,078.94 | 8,844,526 | 140,143 | 54,575 | 8,758.94 | 3,410.94 |
| hash-set | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,021,667 | 31,927.09 | 9,191,334 | 182,516 | 96,948 | 5,703.62 | 3,029.62 |
| hash-set | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 946,798 | 236,699.50 | 8,591,596 | 108,093 | 22,525 | 27,023.25 | 5,631.25 |
| hash-set | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,111,406 | 17,365.72 | 9,882,812 | 268,610 | 183,042 | 4,197.03 | 2,860.03 |
| hash-set | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,161,203 | 36,287.59 | 9,470,406 | 322,052 | 236,484 | 10,064.12 | 7,390.12 |
| hash-set | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 1,022,045 | 1,022,045 | 8,694,090 | 183,781 | 98,213 | 183,781 | 98,213 |
| hash-set | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 1,115,983 | 69,748.94 | 9,121,966 | 278,863 | 193,295 | 17,428.94 | 12,080.94 |
| hash-set | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 1,220,073 | 38,127.28 | 9,588,146 | 380,922 | 295,354 | 11,903.81 | 9,229.81 |
| hash-set | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 1,041,262 | 260,315.50 | 8,780,524 | 202,557 | 116,989 | 50,639.25 | 29,247.25 |
| hash-set | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 1,431,818 | 22,372.16 | 10,523,636 | 589,022 | 503,454 | 9,203.47 | 7,866.47 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,160,558 | 36,267.44 | 9,457,116 | 321,917 | 236,349 | 10,059.91 | 7,385.91 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 949,494 | 949,494 | 8,516,988 | 114,488 | 110,216 | 114,488 | 110,216 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 1,064,789 | 1,064,789 | 8,747,578 | 230,244 | 225,972 | 230,244 | 225,972 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 1,063,637 | 10,636.37 | 8,745,274 | 229,480 | 225,208 | 2,294.80 | 2,252.08 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 1,064,596 | 10,645.96 | 8,755,192 | 230,363 | 226,091 | 2,303.63 | 2,260.91 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 935,137 | 935,137 | 8,502,274 | 98,560 | 94,288 | 98,560 | 94,288 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 934,502 | 934,502 | 8,501,004 | 98,386 | 94,114 | 98,386 | 94,114 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 936,955 | 936,955 | 8,511,910 | 100,321 | 14,753 | 100,321 | 14,753 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,243,583 | 38,861.97 | 9,623,166 | 384,752 | 299,184 | 12,023.50 | 9,349.50 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 1,020,403 | 1,020,403 | 8,678,806 | 183,769 | 98,201 | 183,769 | 98,201 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,020,499 | 1,020,499 | 8,678,998 | 183,865 | 98,297 | 183,865 | 98,297 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 847,601 | 847,601 | 8,321,202 | 12,519 | 8,391 | 12,519 | 8,391 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 1,064,465 | 10,644.65 | 8,746,930 | 230,308 | 226,036 | 2,303.08 | 2,260.36 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,008,367 | 31,511.47 | 8,648,734 | 152,111 | 147,598 | 4,753.47 | 4,612.44 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 847,515 | 847,515 | 8,311,030 | 12,528 | 8,400 | 12,528 | 8,400 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 1,085,543 | 1,085,543 | 8,799,086 | 249,563 | 162,916 | 249,563 | 162,916 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,161,871 | 21,618.71 | 12,555,742 | 1,247,970 | 1,162,587 | 12,479.70 | 11,625.87 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,028,399 | 1,028,399 | 8,694,798 | 191,765 | 106,197 | 191,765 | 106,197 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 940,307 | 940,307 | 8,518,614 | 103,673 | 18,105 | 103,673 | 18,105 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 846,073 | 846,073 | 8,316,146 | 11,859 | 7,731 | 11,859 | 7,731 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 1,030,839 | 1,030,839 | 8,695,678 | 194,243 | 108,675 | 194,243 | 108,675 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 936,066 | 936,066 | 8,506,132 | 99,931 | 14,363 | 99,931 | 14,363 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,161,019 | 36,281.84 | 9,466,038 | 321,906 | 236,338 | 10,059.56 | 7,385.56 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 1,063,551 | 10,635.51 | 8,753,102 | 229,318 | 225,046 | 2,293.18 | 2,250.46 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 944,937 | 944,937 | 8,505,874 | 109,694 | 105,202 | 109,694 | 105,202 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 1,079,614 | 1,079,614 | 8,775,228 | 244,371 | 239,879 | 244,371 | 239,879 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 1,079,656 | 1,079,656 | 8,775,312 | 244,413 | 239,921 | 244,413 | 239,921 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 951,552 | 951,552 | 8,519,104 | 116,309 | 111,817 | 116,309 | 111,817 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 1,316,194 | 13,161.94 | 9,252,388 | 480,912 | 395,134 | 4,809.12 | 3,951.34 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,226,053 | 38,314.16 | 9,072,106 | 390,771 | 304,993 | 12,211.59 | 9,531.03 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 1,093,038 | 34,157.44 | 9,326,076 | 234,153 | 229,430 | 7,317.28 | 7,169.69 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 937,370 | 937,370 | 8,516,740 | 100,442 | 95,950 | 100,442 | 95,950 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 1,094,190 | 34,193.44 | 9,328,380 | 235,305 | 230,582 | 7,353.28 | 7,205.69 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 937,222 | 937,222 | 8,516,444 | 100,294 | 95,802 | 100,294 | 95,802 |
| hash-set | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,020,138 | 1,020,138 | 8,690,276 | 181,617 | 95,839 | 181,617 | 95,839 |
| hash-set | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,083,905 | 67,744.06 | 9,057,810 | 246,528 | 160,750 | 15,408 | 10,046.88 |
| hash-set | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,154,981 | 36,093.16 | 9,457,962 | 315,573 | 229,795 | 9,861.66 | 7,181.09 |
| hash-set | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,033,436 | 258,359 | 8,764,872 | 194,474 | 108,696 | 48,618.50 | 27,174 |
| hash-set | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,298,064 | 20,282.25 | 10,256,128 | 455,011 | 369,233 | 7,109.55 | 5,769.27 |
| hash-set | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,364,181 | 42,630.66 | 9,876,362 | 524,773 | 438,995 | 16,399.16 | 13,718.59 |
| hash-set | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 1,183,036 | 1,183,036 | 9,016,072 | 344,515 | 258,737 | 344,515 | 258,737 |
| hash-set | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 1,292,289 | 80,768.06 | 9,474,578 | 454,912 | 369,134 | 28,432 | 23,070.88 |
| hash-set | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 1,413,141 | 44,160.66 | 9,974,282 | 573,733 | 487,955 | 17,929.16 | 15,248.59 |
| hash-set | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 1,205,316 | 301,329 | 9,108,632 | 366,354 | 280,576 | 91,588.50 | 70,144 |
| hash-set | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 1,657,984 | 25,906 | 10,975,968 | 814,931 | 729,153 | 12,733.30 | 11,393.02 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,363,536 | 42,610.50 | 9,863,072 | 524,638 | 438,860 | 16,394.94 | 13,714.38 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 951,576 | 951,576 | 8,521,152 | 116,314 | 111,822 | 116,314 | 111,822 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 1,079,222 | 1,079,222 | 8,776,444 | 244,421 | 239,929 | 244,421 | 239,929 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 1,077,834 | 10,778.34 | 8,773,668 | 243,677 | 239,064 | 2,436.77 | 2,390.64 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 1,078,793 | 10,787.93 | 8,783,586 | 244,560 | 239,947 | 2,445.60 | 2,399.47 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 937,319 | 937,319 | 8,506,638 | 100,486 | 95,994 | 100,486 | 95,994 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 936,684 | 936,684 | 8,505,368 | 100,312 | 95,820 | 100,312 | 95,820 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,018,592 | 1,018,592 | 8,675,184 | 181,701 | 95,923 | 181,701 | 95,923 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,436,564 | 44,892.62 | 10,009,128 | 577,476 | 491,719 | 18,046.12 | 15,366.22 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 1,181,394 | 1,181,394 | 9,000,788 | 344,503 | 258,725 | 344,503 | 258,725 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,181,490 | 1,181,490 | 9,000,980 | 344,599 | 258,821 | 344,599 | 258,821 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 848,536 | 848,536 | 8,323,072 | 13,198 | 8,846 | 13,198 | 8,846 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 1,078,662 | 10,786.62 | 8,775,324 | 244,505 | 239,892 | 2,445.05 | 2,398.92 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,013,725 | 31,678.91 | 8,659,450 | 157,469 | 152,604 | 4,920.91 | 4,768.88 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 848,450 | 848,450 | 8,312,900 | 13,207 | 8,855 | 13,207 | 8,855 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 1,239,524 | 1,239,524 | 9,107,048 | 403,308 | 316,509 | 403,308 | 316,509 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,196,725 | 21,967.25 | 12,625,450 | 1,282,824 | 1,196,958 | 12,828.24 | 11,969.58 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,189,621 | 1,189,621 | 9,017,242 | 352,730 | 266,952 | 352,730 | 266,952 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 1,022,166 | 1,022,166 | 8,682,332 | 185,275 | 99,497 | 185,275 | 99,497 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 846,772 | 846,772 | 8,317,544 | 12,558 | 8,085 | 12,558 | 8,085 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 1,193,728 | 1,193,728 | 9,021,456 | 356,875 | 271,097 | 356,875 | 271,097 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 1,017,703 | 1,017,703 | 8,669,406 | 181,311 | 95,533 | 181,311 | 95,533 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,363,997 | 42,624.91 | 9,871,994 | 524,627 | 438,849 | 16,394.59 | 13,714.03 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 1,077,748 | 10,777.48 | 8,781,496 | 243,515 | 238,902 | 2,435.15 | 2,389.02 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 847,874 | 847,874 | 8,321,748 | 12,672 | 8,523 | 12,672 | 8,523 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,028,426 | 32,138.31 | 9,186,852 | 169,376 | 165,369 | 5,293 | 5,167.78 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 931,255 | 931,255 | 8,494,510 | 94,558 | 90,409 | 94,558 | 90,409 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 849,084 | 849,084 | 8,330,168 | 12,848 | 8,699 | 12,848 | 8,699 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 847,822 | 847,822 | 8,321,644 | 12,620 | 8,471 | 12,620 | 8,471 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 944,520 | 18,520 | 8,531,040 | 107,728 | 103,579 | 2,112.31 | 2,030.96 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 954,396 | 9,543.96 | 8,550,792 | 117,604 | 113,455 | 1,176.04 | 1,134.55 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 944,513 | 18,519.86 | 8,531,026 | 107,721 | 103,572 | 2,112.18 | 2,030.82 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 954,389 | 9,543.89 | 8,550,778 | 117,597 | 113,448 | 1,175.97 | 1,134.48 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 946,070 | 18,550.39 | 8,536,140 | 107,743 | 103,594 | 2,112.61 | 2,031.25 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 955,485 | 9,554.85 | 8,554,970 | 117,619 | 113,470 | 1,176.19 | 1,134.70 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 928,670 | 928,670 | 8,485,340 | 93,540 | 89,391 | 93,540 | 89,391 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,739 | 29,304.34 | 8,503,478 | 102,609 | 98,460 | 3,206.53 | 3,076.88 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 950,054 | 9,500.54 | 8,518,108 | 115,898 | 111,749 | 1,158.98 | 1,117.49 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 936,268 | 29,258.38 | 8,490,536 | 102,112 | 97,963 | 3,191 | 3,061.34 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 956,625 | 29,894.53 | 8,551,250 | 99,592 | 95,464 | 3,112.25 | 2,983.25 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 930,617 | 930,617 | 8,499,234 | 94,422 | 90,273 | 94,422 | 90,273 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 931,049 | 931,049 | 8,500,098 | 94,248 | 90,099 | 94,248 | 90,099 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 951,684 | 9,516.84 | 8,531,368 | 115,584 | 111,435 | 1,155.84 | 1,114.35 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 937,174 | 29,286.69 | 8,510,348 | 101,968 | 97,819 | 3,186.50 | 3,056.84 |
| history-ring | retained | 100 | len | 1 / call | 1 | 847,734 | 847,734 | 8,311,468 | 12,627 | 8,478 | 12,627 | 8,478 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 848,804 | 848,804 | 8,333,608 | 12,628 | 8,479 | 12,628 | 8,479 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 848,851 | 848,851 | 8,337,702 | 12,637 | 8,488 | 12,637 | 8,488 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 1,599,648 | 15,996.48 | 11,431,296 | 686,422 | 601,288 | 6,864.22 | 6,012.88 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 1,214,557 | 37,954.91 | 9,561,114 | 355,875 | 270,329 | 11,121.09 | 8,447.78 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 1,015,764 | 1,015,764 | 8,665,528 | 179,048 | 93,502 | 179,048 | 93,502 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 929,153 | 929,153 | 8,486,306 | 94,023 | 89,874 | 94,023 | 89,874 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 956,393 | 29,887.28 | 8,540,786 | 99,914 | 95,786 | 3,122.31 | 2,993.31 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 937,569 | 117,196.12 | 8,503,138 | 96,589 | 92,440 | 12,073.62 | 11,555 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 848,484 | 848,484 | 8,322,968 | 13,167 | 8,808 | 13,167 | 8,808 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,026,950 | 32,092.19 | 9,183,900 | 167,900 | 163,562 | 5,246.88 | 5,111.31 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 931,787 | 931,787 | 8,495,574 | 94,975 | 90,616 | 94,975 | 90,616 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 849,694 | 849,694 | 8,331,388 | 13,343 | 8,984 | 13,343 | 8,984 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 848,432 | 848,432 | 8,322,864 | 13,115 | 8,756 | 13,115 | 8,756 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 944,602 | 18,521.61 | 8,531,204 | 107,695 | 103,336 | 2,111.67 | 2,026.20 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 954,302 | 9,543.02 | 8,550,604 | 117,395 | 113,036 | 1,173.95 | 1,130.36 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 944,595 | 18,521.47 | 8,531,190 | 107,688 | 103,329 | 2,111.53 | 2,026.06 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 954,295 | 9,542.95 | 8,550,590 | 117,388 | 113,029 | 1,173.88 | 1,130.29 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 946,152 | 18,552 | 8,536,304 | 107,710 | 103,351 | 2,111.96 | 2,026.49 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 955,391 | 9,553.91 | 8,554,782 | 117,410 | 113,051 | 1,174.10 | 1,130.51 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 929,198 | 929,198 | 8,486,396 | 94,068 | 89,588 | 94,068 | 89,588 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,915 | 29,309.84 | 8,503,830 | 102,785 | 98,305 | 3,212.03 | 3,072.03 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 949,966 | 9,499.66 | 8,517,932 | 115,810 | 111,330 | 1,158.10 | 1,113.30 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 936,532 | 29,266.62 | 8,491,064 | 102,376 | 97,896 | 3,199.25 | 3,059.25 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 958,355 | 29,948.59 | 8,554,710 | 101,322 | 96,863 | 3,166.31 | 3,026.97 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 931,051 | 931,051 | 8,500,102 | 94,741 | 90,382 | 94,741 | 90,382 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 931,267 | 931,267 | 8,500,534 | 94,587 | 90,107 | 94,587 | 90,107 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 951,590 | 9,515.90 | 8,531,180 | 115,375 | 111,016 | 1,153.75 | 1,110.16 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 937,350 | 29,292.19 | 8,510,700 | 102,144 | 97,664 | 3,192 | 3,052 |
| history-ring | stable | 100 | len | 1 / call | 1 | 848,344 | 848,344 | 8,312,688 | 13,122 | 8,763 | 13,122 | 8,763 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 849,414 | 849,414 | 8,334,828 | 13,123 | 8,764 | 13,123 | 8,764 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 849,461 | 849,461 | 8,338,922 | 13,132 | 8,773 | 13,132 | 8,773 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 1,695,758 | 16,957.58 | 11,623,516 | 782,532 | 697,040 | 7,825.32 | 6,970.40 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 1,354,013 | 42,312.91 | 9,840,026 | 495,331 | 409,454 | 15,479.09 | 12,795.44 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 1,176,030 | 1,176,030 | 8,986,060 | 339,199 | 253,443 | 339,199 | 253,443 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 929,681 | 929,681 | 8,487,362 | 94,551 | 90,071 | 94,551 | 90,071 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 958,123 | 29,941.34 | 8,544,246 | 101,644 | 97,185 | 3,176.38 | 3,037.03 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 938,340 | 117,292.50 | 8,504,680 | 97,190 | 92,852 | 12,148.75 | 11,606.50 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 937,027 | 937,027 | 8,490,054 | 114,284 | 110,012 | 114,284 | 110,012 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 1,011,583 | 10,115.83 | 8,639,166 | 188,840 | 184,568 | 1,888.40 | 1,845.68 |
| map | retained | 100 | any_first | 1 / entries | 1 | 937,056 | 937,056 | 8,490,112 | 114,313 | 110,041 | 114,313 | 110,041 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 1,012,504 | 10,125.04 | 8,641,008 | 189,761 | 185,489 | 1,897.61 | 1,854.89 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,135,374 | 21,353.74 | 10,890,748 | 1,312,593 | 1,227,025 | 13,125.93 | 12,270.25 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 1,482,933 | 46,341.66 | 9,585,866 | 660,152 | 574,584 | 20,629.75 | 17,955.75 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 961,381 | 38,455.24 | 8,546,762 | 139,411 | 135,139 | 5,576.44 | 5,405.56 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 923,819 | 923,819 | 8,497,638 | 99,404 | 95,132 | 99,404 | 95,132 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 923,715 | 923,715 | 8,497,430 | 99,300 | 95,028 | 99,300 | 95,028 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,403,057 | 24,030.57 | 11,428,114 | 1,581,106 | 1,494,101 | 15,811.06 | 14,941.01 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,420,450 | 34,204.50 | 13,468,900 | 2,597,454 | 2,511,886 | 25,974.54 | 25,118.86 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 945,162 | 37,806.48 | 8,522,324 | 124,225 | 119,953 | 4,969 | 4,798.12 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 955,430 | 38,217.20 | 8,546,860 | 134,455 | 130,183 | 5,378.20 | 5,207.32 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 1,007,626 | 1,007,626 | 8,649,252 | 184,606 | 99,038 | 184,606 | 99,038 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 923,871 | 923,871 | 8,481,742 | 101,312 | 15,744 | 101,312 | 15,744 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,427,059 | 44,595.59 | 9,990,118 | 600,462 | 514,894 | 18,764.44 | 16,090.44 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,460,350 | 45,635.94 | 10,056,700 | 633,753 | 548,185 | 19,804.78 | 17,130.78 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,698,636 | 53,082.38 | 10,533,272 | 872,039 | 786,471 | 27,251.22 | 24,577.22 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,386,496 | 23,864.96 | 11,402,992 | 1,565,578 | 1,478,573 | 15,655.78 | 14,785.73 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,339,978 | 23,399.78 | 11,319,956 | 1,516,868 | 1,431,300 | 15,168.68 | 14,313 |
| map | retained | 100 | find_first | 1 / entries | 1 | 937,671 | 937,671 | 8,493,342 | 114,303 | 110,031 | 114,303 | 110,031 |
| map | retained | 100 | find_last | 100 / entries | 1 | 1,012,865 | 10,128.65 | 8,643,730 | 189,497 | 185,225 | 1,894.97 | 1,852.25 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 972,752 | 19,073.57 | 8,563,504 | 149,384 | 145,112 | 2,929.10 | 2,845.33 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 1,012,090 | 10,120.90 | 8,642,180 | 189,644 | 185,372 | 1,896.44 | 1,853.72 |
| map | retained | 100 | first | 1 / calls | 1 | 938,171 | 938,171 | 8,496,342 | 114,784 | 110,512 | 114,784 | 110,512 |
| map | retained | 100 | fold | 100 / entries | 1 | 1,019,667 | 10,196.67 | 8,657,334 | 197,754 | 193,482 | 1,977.54 | 1,934.82 |
| map | retained | 100 | for_each | 100 / entries | 1 | 1,011,903 | 10,119.03 | 8,649,806 | 189,914 | 185,642 | 1,899.14 | 1,856.42 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 3,296,091 | 32,960.91 | 13,220,182 | 2,475,192 | 2,388,135 | 24,751.92 | 23,881.35 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 1,072,524 | 33,516.38 | 9,275,048 | 224,382 | 220,110 | 7,011.94 | 6,878.44 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 922,869 | 922,869 | 8,477,738 | 99,868 | 95,596 | 99,868 | 95,596 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 924,763 | 924,763 | 8,501,526 | 99,723 | 95,451 | 99,723 | 95,451 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 923,346 | 923,346 | 8,498,692 | 99,228 | 94,956 | 99,228 | 94,956 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 921,905 | 921,905 | 8,475,810 | 99,365 | 95,093 | 99,365 | 95,093 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 1,013,976 | 1,013,976 | 8,665,952 | 190,918 | 105,350 | 190,918 | 105,350 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 1,015,822 | 1,015,822 | 8,669,644 | 192,764 | 107,196 | 192,764 | 107,196 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 835,421 | 835,421 | 8,296,842 | 12,583 | 8,455 | 12,583 | 8,455 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 955,521 | 38,220.84 | 8,539,042 | 134,622 | 130,350 | 5,384.88 | 5,214 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 1,013,585 | 10,135.85 | 8,645,170 | 191,672 | 187,400 | 1,916.72 | 1,874 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 956,307 | 29,884.59 | 8,530,614 | 134,394 | 130,122 | 4,199.81 | 4,066.31 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 960,742 | 30,023.19 | 8,557,484 | 139,767 | 135,495 | 4,367.72 | 4,234.22 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 1,022,988 | 10,229.88 | 8,671,976 | 200,999 | 196,727 | 2,009.99 | 1,967.27 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 966,002 | 30,187.56 | 8,558,004 | 144,013 | 139,741 | 4,500.41 | 4,366.91 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 980,828 | 9,808.28 | 8,579,656 | 158,915 | 154,643 | 1,589.15 | 1,546.43 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 944,420 | 29,513.12 | 8,506,840 | 122,507 | 118,235 | 3,828.34 | 3,694.84 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 954,116 | 38,164.64 | 8,562,232 | 130,512 | 126,240 | 5,220.48 | 5,049.60 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 948,874 | 37,954.96 | 8,543,748 | 125,346 | 121,074 | 5,013.84 | 4,842.96 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 988,364 | 9,883.64 | 8,602,728 | 166,375 | 162,103 | 1,663.75 | 1,621.03 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 952,316 | 29,759.88 | 8,530,632 | 130,327 | 126,055 | 4,072.72 | 3,939.22 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 946,229 | 37,849.16 | 8,528,458 | 125,254 | 120,982 | 5,010.16 | 4,839.28 |
| map | retained | 100 | last | 1 / calls | 1 | 940,297 | 940,297 | 8,498,594 | 116,929 | 112,657 | 116,929 | 112,657 |
| map | retained | 100 | len | 1 / calls | 1 | 835,324 | 835,324 | 8,286,648 | 12,581 | 8,453 | 12,581 | 8,453 |
| map | retained | 100 | new | 1 / calls | 1 | 1,069,634 | 1,069,634 | 8,771,268 | 248,697 | 162,050 | 248,697 | 162,050 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 1,042,524 | 1,042,524 | 8,713,048 | 220,170 | 134,602 | 220,170 | 134,602 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 1,036,508 | 1,036,508 | 8,699,016 | 213,064 | 127,496 | 213,064 | 127,496 |
| map | retained | 100 | populate | 100 / entry | 1 | 3,174,851 | 31,748.51 | 14,423,702 | 2,533,196 | 2,447,981 | 25,331.96 | 24,479.81 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 1,012,466 | 1,012,466 | 8,656,932 | 190,314 | 104,746 | 190,314 | 104,746 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 1,014,312 | 1,014,312 | 8,660,624 | 192,160 | 106,592 | 192,160 | 106,592 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 968,531 | 38,741.24 | 8,581,062 | 145,022 | 140,750 | 5,800.88 | 5,630 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 961,320 | 38,452.80 | 8,558,640 | 139,130 | 134,858 | 5,565.20 | 5,394.32 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 953,818 | 38,152.72 | 8,559,636 | 130,233 | 125,961 | 5,209.32 | 5,038.44 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 948,361 | 37,934.44 | 8,540,722 | 124,852 | 120,580 | 4,994.08 | 4,823.20 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 966,934 | 38,677.36 | 8,585,868 | 143,349 | 139,077 | 5,733.96 | 5,563.08 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 961,209 | 38,448.36 | 8,566,418 | 137,700 | 133,428 | 5,508 | 5,337.12 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 1,119,033 | 1,119,033 | 8,876,066 | 295,975 | 210,407 | 295,975 | 210,407 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 939,434 | 939,434 | 8,516,868 | 116,376 | 30,808 | 116,376 | 30,808 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 1,008,493 | 1,008,493 | 8,656,986 | 185,416 | 99,848 | 185,416 | 99,848 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 923,859 | 923,859 | 8,487,718 | 101,243 | 15,675 | 101,243 | 15,675 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,106,593 | 51,065.93 | 16,835,186 | 4,282,605 | 4,197,037 | 42,826.05 | 41,970.37 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 1,807,077 | 56,471.16 | 10,236,154 | 983,089 | 897,521 | 30,721.53 | 28,047.53 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 949,989 | 29,687.16 | 8,547,978 | 127,922 | 123,650 | 3,997.56 | 3,864.06 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 961,644 | 30,051.38 | 8,575,288 | 139,539 | 135,267 | 4,360.59 | 4,227.09 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 949,541 | 29,673.16 | 8,551,082 | 127,436 | 123,164 | 3,982.38 | 3,848.88 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 949,512 | 29,672.25 | 8,549,024 | 127,426 | 123,154 | 3,982.06 | 3,848.56 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 959,677 | 29,989.91 | 8,561,354 | 138,645 | 134,373 | 4,332.66 | 4,199.16 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 960,651 | 30,020.34 | 8,577,302 | 138,508 | 134,236 | 4,328.38 | 4,194.88 |
| map | retained | 100 | storage | 1 / calls | 1 | 833,873 | 833,873 | 8,291,746 | 11,903 | 7,775 | 11,903 | 7,775 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 1,014,374 | 1,014,374 | 8,662,748 | 191,354 | 105,786 | 191,354 | 105,786 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 1,015,374 | 1,015,374 | 8,664,748 | 192,815 | 107,247 | 192,815 | 107,247 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 1,121,614 | 1,121,614 | 8,889,228 | 296,631 | 211,063 | 296,631 | 211,063 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 940,411 | 940,411 | 8,526,822 | 116,350 | 30,782 | 116,350 | 30,782 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 1,119,406 | 1,119,406 | 8,872,812 | 296,386 | 210,818 | 296,386 | 210,818 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 938,934 | 938,934 | 8,511,868 | 116,375 | 30,807 | 116,375 | 30,807 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,699,581 | 53,111.91 | 10,543,162 | 871,993 | 786,425 | 27,249.78 | 24,575.78 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 1,111,809 | 11,118.09 | 8,849,618 | 289,820 | 285,548 | 2,898.20 | 2,855.48 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 988,027 | 30,875.84 | 8,602,054 | 166,038 | 161,766 | 5,188.69 | 5,055.19 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 944,702 | 37,788.08 | 8,523,404 | 123,746 | 119,474 | 4,949.84 | 4,778.96 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 956,114 | 38,244.56 | 8,538,228 | 134,125 | 129,853 | 5,365 | 5,194.12 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 1,008,510 | 1,008,510 | 8,655,020 | 185,452 | 99,884 | 185,452 | 99,884 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 1,019,416 | 1,019,416 | 8,676,832 | 196,358 | 110,790 | 196,358 | 110,790 |
| map | retained | 100 | values_full | 100 / entries | 1 | 1,012,689 | 10,126.89 | 8,647,378 | 190,738 | 186,466 | 1,907.38 | 1,864.66 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 955,751 | 29,867.22 | 8,533,502 | 133,800 | 129,528 | 4,181.25 | 4,047.75 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 954,995 | 38,199.80 | 8,549,990 | 133,982 | 129,710 | 5,359.28 | 5,188.40 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 944,309 | 944,309 | 8,504,618 | 121,310 | 116,807 | 121,310 | 116,807 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 1,021,625 | 10,216.25 | 8,659,250 | 198,626 | 194,123 | 1,986.26 | 1,941.23 |
| map | stable | 100 | any_first | 1 / entries | 1 | 944,338 | 944,338 | 8,504,676 | 121,339 | 116,836 | 121,339 | 116,836 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 1,022,546 | 10,225.46 | 8,661,092 | 199,547 | 195,044 | 1,995.47 | 1,950.44 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,305,094 | 23,050.94 | 11,230,188 | 1,482,056 | 1,396,295 | 14,820.56 | 13,962.95 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 1,664,539 | 52,016.84 | 9,949,078 | 841,501 | 755,740 | 26,296.91 | 23,616.88 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 968,284 | 38,731.36 | 8,560,568 | 146,314 | 141,690 | 5,852.56 | 5,667.60 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 851,189 | 851,189 | 8,352,378 | 26,518 | 22,015 | 26,518 | 22,015 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 851,085 | 851,085 | 8,352,170 | 26,414 | 21,911 | 26,414 | 21,911 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,367,470 | 23,674.70 | 11,356,940 | 1,545,519 | 1,458,155 | 15,455.19 | 14,581.55 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,684,975 | 36,849.75 | 13,997,950 | 2,862,100 | 2,776,198 | 28,621 | 27,761.98 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 953,074 | 38,122.96 | 8,538,148 | 132,137 | 127,513 | 5,285.48 | 5,100.52 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 962,431 | 38,497.24 | 8,560,862 | 141,456 | 136,832 | 5,658.24 | 5,473.28 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 1,174,723 | 1,174,723 | 8,983,446 | 351,446 | 265,685 | 351,446 | 265,685 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 931,210 | 931,210 | 8,496,420 | 108,394 | 22,633 | 108,394 | 22,633 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,708,579 | 53,393.09 | 10,553,158 | 881,725 | 795,964 | 27,553.91 | 24,873.88 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,742,641 | 54,457.53 | 10,621,282 | 915,787 | 830,026 | 28,618.34 | 25,938.31 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,974,275 | 61,696.09 | 11,084,550 | 1,147,421 | 1,061,660 | 35,856.91 | 33,176.88 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,462,565 | 24,625.65 | 11,555,130 | 1,641,647 | 1,554,283 | 16,416.47 | 15,542.83 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,405,571 | 24,055.71 | 11,451,142 | 1,582,582 | 1,496,680 | 15,825.82 | 14,966.80 |
| map | stable | 100 | find_first | 1 / entries | 1 | 944,953 | 944,953 | 8,507,906 | 121,329 | 116,826 | 121,329 | 116,826 |
| map | stable | 100 | find_last | 100 / entries | 1 | 1,022,907 | 10,229.07 | 8,663,814 | 199,283 | 194,780 | 1,992.83 | 1,947.80 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 981,414 | 19,243.41 | 8,580,828 | 157,790 | 153,287 | 3,093.92 | 3,005.63 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 1,022,132 | 10,221.32 | 8,662,264 | 199,430 | 194,927 | 1,994.30 | 1,949.27 |
| map | stable | 100 | first | 1 / calls | 1 | 945,453 | 945,453 | 8,510,906 | 121,810 | 117,307 | 121,810 | 117,307 |
| map | stable | 100 | fold | 100 / entries | 1 | 1,029,473 | 10,294.73 | 8,676,946 | 207,560 | 202,936 | 2,075.60 | 2,029.36 |
| map | stable | 100 | for_each | 100 / entries | 1 | 1,021,709 | 10,217.09 | 8,669,418 | 199,720 | 195,096 | 1,997.20 | 1,950.96 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 3,540,074 | 35,400.74 | 13,708,148 | 2,719,175 | 2,631,832 | 27,191.75 | 26,318.32 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 1,212,950 | 37,904.69 | 9,555,900 | 364,566 | 360,084 | 11,392.69 | 11,252.62 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 930,337 | 930,337 | 8,492,674 | 107,080 | 102,577 | 107,080 | 102,577 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 932,231 | 932,231 | 8,516,462 | 106,935 | 102,432 | 106,935 | 102,432 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 850,716 | 850,716 | 8,353,432 | 26,342 | 21,839 | 26,342 | 21,839 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 849,275 | 849,275 | 8,330,550 | 26,479 | 21,976 | 26,479 | 21,976 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 1,180,635 | 1,180,635 | 8,999,270 | 357,320 | 271,559 | 357,320 | 271,559 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 1,182,694 | 1,182,694 | 9,003,388 | 359,379 | 273,618 | 359,379 | 273,618 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 836,356 | 836,356 | 8,298,712 | 13,262 | 8,910 | 13,262 | 8,910 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 962,522 | 38,500.88 | 8,553,044 | 141,623 | 136,999 | 5,664.92 | 5,479.96 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 1,023,391 | 10,233.91 | 8,664,782 | 201,478 | 196,854 | 2,014.78 | 1,968.54 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 964,043 | 30,126.34 | 8,546,086 | 142,130 | 137,506 | 4,441.56 | 4,297.06 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 968,901 | 30,278.16 | 8,573,802 | 147,926 | 143,198 | 4,622.69 | 4,474.94 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 1,032,999 | 10,329.99 | 8,691,998 | 211,010 | 206,282 | 2,110.10 | 2,062.82 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 973,943 | 30,435.72 | 8,573,886 | 151,954 | 147,226 | 4,748.56 | 4,600.81 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 991,074 | 9,910.74 | 8,600,148 | 169,161 | 164,537 | 1,691.61 | 1,645.37 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 952,332 | 29,760.38 | 8,522,664 | 130,419 | 125,795 | 4,075.59 | 3,931.09 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 962,459 | 38,498.36 | 8,578,918 | 138,855 | 134,127 | 5,554.20 | 5,365.08 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 956,786 | 38,271.44 | 8,559,572 | 133,258 | 128,634 | 5,330.32 | 5,145.36 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 999,041 | 9,990.41 | 8,624,082 | 177,052 | 172,324 | 1,770.52 | 1,723.24 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 960,659 | 30,020.59 | 8,547,318 | 138,670 | 133,942 | 4,333.44 | 4,185.69 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 954,141 | 38,165.64 | 8,544,282 | 133,166 | 128,542 | 5,326.64 | 5,141.68 |
| map | stable | 100 | last | 1 / calls | 1 | 867,765 | 867,765 | 8,353,530 | 44,141 | 39,638 | 44,141 | 39,638 |
| map | stable | 100 | len | 1 / calls | 1 | 836,259 | 836,259 | 8,288,518 | 13,260 | 8,908 | 13,260 | 8,908 |
| map | stable | 100 | new | 1 / calls | 1 | 1,222,334 | 1,222,334 | 9,076,668 | 401,397 | 314,477 | 401,397 | 314,477 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 1,209,881 | 1,209,881 | 9,047,762 | 387,270 | 301,509 | 387,270 | 301,509 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 1,203,865 | 1,203,865 | 9,033,730 | 380,164 | 294,403 | 380,164 | 294,403 |
| map | stable | 100 | populate | 100 / entry | 1 | 3,362,909 | 33,629.09 | 14,799,818 | 2,721,254 | 2,635,573 | 27,212.54 | 26,355.73 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 1,178,868 | 1,178,868 | 8,989,736 | 356,716 | 270,813 | 356,716 | 270,813 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 1,180,927 | 1,180,927 | 8,993,854 | 358,775 | 272,872 | 358,775 | 272,872 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 979,324 | 39,172.96 | 8,602,648 | 155,815 | 151,087 | 6,232.60 | 6,043.48 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 971,682 | 38,867.28 | 8,579,364 | 149,492 | 144,868 | 5,979.68 | 5,794.72 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 962,161 | 38,486.44 | 8,576,322 | 138,576 | 133,848 | 5,543.04 | 5,353.92 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 956,273 | 38,250.92 | 8,556,546 | 132,764 | 128,140 | 5,310.56 | 5,125.60 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 977,727 | 39,109.08 | 8,607,454 | 154,142 | 149,414 | 6,165.68 | 5,976.56 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 971,571 | 38,862.84 | 8,587,142 | 148,062 | 143,438 | 5,922.48 | 5,737.52 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 1,290,264 | 1,290,264 | 9,218,528 | 466,949 | 381,188 | 466,949 | 381,188 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 947,261 | 947,261 | 8,532,522 | 123,946 | 38,185 | 123,946 | 38,185 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 1,175,284 | 1,175,284 | 8,990,568 | 351,950 | 266,189 | 351,950 | 266,189 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 931,198 | 931,198 | 8,502,396 | 108,325 | 22,564 | 108,325 | 22,564 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,627,718 | 56,277.18 | 17,877,436 | 4,803,851 | 4,717,948 | 48,038.51 | 47,179.48 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 2,046,010 | 63,937.81 | 10,714,020 | 1,222,143 | 1,136,240 | 38,191.97 | 35,507.50 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 958,324 | 29,947.62 | 8,564,648 | 136,257 | 131,529 | 4,258.03 | 4,110.28 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 969,803 | 30,306.34 | 8,591,606 | 147,698 | 142,970 | 4,615.56 | 4,467.81 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 957,876 | 29,933.62 | 8,567,752 | 135,771 | 131,043 | 4,242.84 | 4,095.09 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 957,847 | 29,932.72 | 8,565,694 | 135,761 | 131,033 | 4,242.53 | 4,094.78 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 967,836 | 30,244.88 | 8,577,672 | 146,804 | 142,076 | 4,587.62 | 4,439.88 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 968,810 | 30,275.31 | 8,593,620 | 146,667 | 141,939 | 4,583.34 | 4,435.59 |
| map | stable | 100 | storage | 1 / calls | 1 | 834,572 | 834,572 | 8,293,144 | 12,602 | 8,129 | 12,602 | 8,129 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 1,181,131 | 1,181,131 | 8,996,262 | 357,854 | 272,093 | 357,854 | 272,093 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 1,182,246 | 1,182,246 | 8,998,492 | 359,430 | 273,669 | 359,430 | 273,669 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 1,292,943 | 1,292,943 | 9,231,886 | 467,703 | 381,942 | 467,703 | 381,942 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 948,238 | 948,238 | 8,542,476 | 123,920 | 38,159 | 123,920 | 38,159 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 1,290,735 | 1,290,735 | 9,215,470 | 467,458 | 381,697 | 467,458 | 381,697 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 946,761 | 946,761 | 8,527,522 | 123,945 | 38,184 | 123,945 | 38,184 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,975,220 | 61,725.62 | 11,094,440 | 1,147,375 | 1,061,614 | 35,855.47 | 33,175.44 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 1,121,615 | 11,216.15 | 8,869,230 | 299,626 | 295,002 | 2,996.26 | 2,950.02 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 995,763 | 31,117.59 | 8,617,526 | 173,774 | 169,150 | 5,430.44 | 5,285.94 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 952,614 | 38,104.56 | 8,539,228 | 131,658 | 127,034 | 5,266.32 | 5,081.36 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 963,115 | 38,524.60 | 8,552,230 | 141,126 | 136,502 | 5,645.04 | 5,460.08 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 1,175,301 | 1,175,301 | 8,988,602 | 351,986 | 266,225 | 351,986 | 266,225 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 1,190,483 | 1,190,483 | 9,018,966 | 367,168 | 281,407 | 367,168 | 281,407 |
| map | stable | 100 | values_full | 100 / entries | 1 | 1,022,495 | 10,224.95 | 8,666,990 | 200,544 | 195,920 | 2,005.44 | 1,959.20 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 963,487 | 30,108.97 | 8,548,974 | 141,536 | 136,912 | 4,423 | 4,278.50 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 961,996 | 38,479.84 | 8,563,992 | 140,983 | 136,359 | 5,639.32 | 5,454.36 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 1,244,629 | 38,894.66 | 11,741,258 | 214,537 | 210,265 | 6,704.28 | 6,570.78 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 927,622 | 927,622 | 8,563,244 | 96,960 | 92,688 | 96,960 | 92,688 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 943,493 | 943,493 | 8,594,986 | 99,655 | 95,383 | 99,655 | 95,383 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,433,442 | 44,795.06 | 12,622,884 | 400,091 | 314,440 | 12,502.84 | 9,826.25 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 1,029,376 | 1,029,376 | 8,774,752 | 184,655 | 99,004 | 184,655 | 99,004 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 1,260,011 | 39,375.34 | 11,762,022 | 230,014 | 225,742 | 7,187.94 | 7,054.44 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 926,460 | 926,460 | 8,550,920 | 97,065 | 92,793 | 97,065 | 92,793 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 943,564 | 943,564 | 8,585,128 | 100,159 | 95,887 | 100,159 | 95,887 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 1,075,130 | 10,751.30 | 8,766,260 | 240,054 | 235,903 | 2,400.54 | 2,359.03 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 1,074,787 | 10,747.87 | 8,783,574 | 238,661 | 234,510 | 2,386.61 | 2,345.10 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,930,130 | 60,316.56 | 10,996,260 | 979,771 | 893,756 | 30,617.84 | 27,929.88 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 1,040,878 | 1,040,878 | 8,719,756 | 200,656 | 114,772 | 200,656 | 114,772 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 847,693 | 847,693 | 8,321,386 | 12,611 | 8,483 | 12,611 | 8,483 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 955,386 | 955,386 | 8,620,772 | 112,046 | 107,774 | 112,046 | 107,774 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 987,325 | 30,853.91 | 8,684,650 | 143,985 | 139,713 | 4,499.53 | 4,366.03 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 1,024,334 | 10,243.34 | 8,666,668 | 189,328 | 185,056 | 1,893.28 | 1,850.56 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 1,075,286 | 10,752.86 | 8,776,572 | 240,115 | 235,964 | 2,401.15 | 2,359.64 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 1,024,029 | 10,240.29 | 8,684,058 | 187,973 | 183,701 | 1,879.73 | 1,837.01 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 1,074,837 | 10,748.37 | 8,791,674 | 238,635 | 234,484 | 2,386.35 | 2,344.84 |
| node-store | retained | 100 | len | 1 / call | 1 | 847,607 | 847,607 | 8,311,214 | 12,620 | 8,492 | 12,620 | 8,492 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 3,968,907 | 39,689.07 | 16,169,814 | 2,834,421 | 2,748,780 | 28,344.21 | 27,487.80 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 3,633,442 | 113,545.06 | 16,514,884 | 2,603,388 | 2,517,737 | 81,355.88 | 78,679.28 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 954,718 | 954,718 | 8,613,436 | 124,805 | 39,154 | 124,805 | 39,154 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 1,179,904 | 1,179,904 | 9,063,808 | 336,442 | 250,791 | 336,442 | 250,791 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 953,328 | 953,328 | 8,606,656 | 110,753 | 106,481 | 110,753 | 106,481 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 1,194,035 | 1,194,035 | 9,088,070 | 253,181 | 248,913 | 253,181 | 248,913 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 1,205,630 | 1,205,630 | 9,111,260 | 250,015 | 245,638 | 250,015 | 245,638 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 1,054,997 | 10,549.97 | 8,739,994 | 218,539 | 214,267 | 2,185.39 | 2,142.67 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 1,096,423 | 10,964.23 | 8,822,846 | 259,965 | 255,693 | 2,599.65 | 2,556.93 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 1,186,308 | 1,186,308 | 8,990,616 | 239,119 | 234,742 | 239,119 | 234,742 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 843,910 | 843,910 | 8,305,820 | 9,753 | 5,625 | 9,753 | 5,625 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 1,382,137 | 43,191.78 | 12,016,274 | 351,909 | 347,427 | 10,997.16 | 10,857.09 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 857,568 | 857,568 | 8,423,136 | 26,650 | 22,147 | 26,650 | 22,147 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 870,796 | 870,796 | 8,449,592 | 26,702 | 22,199 | 26,702 | 22,199 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,726,779 | 53,961.84 | 13,209,558 | 693,292 | 607,448 | 21,665.38 | 18,982.75 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 1,196,619 | 1,196,619 | 9,109,238 | 351,641 | 265,797 | 351,641 | 265,797 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 1,400,655 | 43,770.47 | 12,043,310 | 370,522 | 366,040 | 11,578.81 | 11,438.75 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 856,406 | 856,406 | 8,410,812 | 26,755 | 22,252 | 26,755 | 22,252 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 870,965 | 870,965 | 8,439,930 | 27,304 | 22,801 | 27,304 | 22,801 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 1,085,796 | 10,857.96 | 8,787,592 | 250,674 | 246,050 | 2,506.74 | 2,460.50 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 1,085,453 | 10,854.53 | 8,804,906 | 249,281 | 244,657 | 2,492.81 | 2,446.57 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,205,811 | 68,931.59 | 11,547,622 | 1,255,250 | 1,168,938 | 39,226.56 | 36,529.31 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 1,207,393 | 1,207,393 | 9,052,786 | 367,029 | 280,675 | 367,029 | 280,675 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 848,612 | 848,612 | 8,323,224 | 13,274 | 8,922 | 13,274 | 8,922 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 882,689 | 882,689 | 8,475,378 | 39,093 | 34,590 | 39,093 | 34,590 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 994,726 | 31,085.19 | 8,699,452 | 151,130 | 146,627 | 4,722.81 | 4,582.09 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 1,033,816 | 10,338.16 | 8,685,632 | 198,554 | 194,051 | 1,985.54 | 1,940.51 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 1,085,952 | 10,859.52 | 8,797,904 | 250,735 | 246,111 | 2,507.35 | 2,461.11 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 1,033,511 | 10,335.11 | 8,703,022 | 197,199 | 192,696 | 1,971.99 | 1,926.96 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 1,085,503 | 10,855.03 | 8,813,006 | 249,255 | 244,631 | 2,492.55 | 2,446.31 |
| node-store | stable | 100 | len | 1 / call | 1 | 848,526 | 848,526 | 8,313,052 | 13,283 | 8,931 | 13,283 | 8,931 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 4,162,706 | 41,627.06 | 16,557,412 | 3,027,404 | 2,941,475 | 30,274.04 | 29,414.75 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,973,603 | 124,175.09 | 17,195,206 | 2,943,413 | 2,857,569 | 91,981.66 | 89,299.03 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 964,633 | 964,633 | 8,633,266 | 134,463 | 48,619 | 134,463 | 48,619 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 1,347,002 | 1,347,002 | 9,398,004 | 503,283 | 417,439 | 503,283 | 417,439 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 880,395 | 880,395 | 8,460,790 | 37,820 | 33,196 | 37,820 | 33,196 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 1,195,170 | 1,195,170 | 9,090,340 | 253,835 | 249,347 | 253,835 | 249,347 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 1,205,569 | 1,205,569 | 9,111,138 | 249,638 | 245,051 | 249,638 | 245,051 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 1,075,990 | 10,759.90 | 8,781,980 | 239,276 | 234,773 | 2,392.76 | 2,347.73 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 1,130,323 | 11,303.23 | 8,890,646 | 293,609 | 289,106 | 2,936.09 | 2,891.06 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 1,185,469 | 1,185,469 | 8,988,938 | 237,964 | 233,377 | 237,964 | 233,377 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 844,620 | 844,620 | 8,307,240 | 10,463 | 5,990 | 10,463 | 5,990 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 6,931,196 | 69,311.96 | 20,482,392 | 6,096,171 | 6,010,603 | 60,961.71 | 60,106.03 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 3,134,115 | 97,941.09 | 12,888,230 | 2,299,090 | 2,213,928 | 71,846.56 | 69,185.25 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 932,626 | 932,626 | 8,515,252 | 94,362 | 90,234 | 94,362 | 90,234 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 931,893 | 931,893 | 8,513,786 | 93,629 | 89,501 | 93,629 | 89,501 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 948,497 | 316,165.67 | 8,560,994 | 98,477 | 94,349 | 32,825.67 | 31,449.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 1,039,047 | 1,039,047 | 8,882,094 | 184,165 | 179,893 | 184,165 | 179,893 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 1,375,075 | 52,887.50 | 9,414,150 | 408,106 | 403,520 | 15,696.38 | 15,520 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 1,339,697 | 66,984.85 | 9,475,394 | 387,723 | 383,210 | 19,386.15 | 19,160.50 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 1,257,490 | 83,832.67 | 9,224,980 | 334,340 | 329,858 | 22,289.33 | 21,990.53 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 1,270,070 | 12,700.70 | 9,172,140 | 434,901 | 430,773 | 4,349.01 | 4,307.73 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,191,727 | 11,917.27 | 9,019,454 | 356,520 | 352,392 | 3,565.20 | 3,523.92 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 1,178,980 | 1,178,980 | 8,991,960 | 342,384 | 257,222 | 342,384 | 257,222 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 1,032,169 | 1,032,169 | 8,684,338 | 195,672 | 191,544 | 195,672 | 191,544 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 1,112,044 | 34,751.38 | 9,354,088 | 253,270 | 249,142 | 7,914.69 | 7,785.69 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 930,965 | 930,965 | 8,493,930 | 94,388 | 90,260 | 94,388 | 90,260 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 992,231 | 31,007.22 | 9,114,462 | 148,950 | 144,822 | 4,654.69 | 4,525.69 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 929,744 | 929,744 | 8,491,488 | 93,628 | 89,500 | 93,628 | 89,500 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 1,176,902 | 1,176,902 | 8,991,804 | 340,268 | 255,106 | 340,268 | 255,106 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 2,436,352 | 76,136 | 12,008,704 | 1,577,521 | 1,492,359 | 49,297.53 | 46,636.22 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 1,218,601 | 1,218,601 | 9,075,202 | 381,967 | 296,805 | 381,967 | 296,805 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 847,670 | 847,670 | 8,321,340 | 12,588 | 8,460 | 12,588 | 8,460 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 1,273,699 | 12,736.99 | 9,165,398 | 439,542 | 435,414 | 4,395.42 | 4,354.14 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,105,467 | 34,545.84 | 8,828,934 | 271,310 | 267,182 | 8,478.44 | 8,349.44 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 1,269,336 | 12,693.36 | 9,156,672 | 435,179 | 431,051 | 4,351.79 | 4,310.51 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 1,267,867 | 12,678.67 | 9,171,734 | 432,660 | 428,532 | 4,326.60 | 4,285.32 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 1,028,384 | 1,028,384 | 8,674,768 | 191,900 | 187,772 | 191,900 | 187,772 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 847,562 | 847,562 | 8,311,124 | 12,575 | 8,447 | 12,575 | 8,447 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 936,714 | 936,714 | 8,539,428 | 95,935 | 91,807 | 95,935 | 91,807 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 931,865 | 931,865 | 8,529,730 | 93,292 | 89,164 | 93,292 | 89,164 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 1,082,340 | 1,082,340 | 8,792,680 | 246,360 | 159,713 | 246,360 | 159,713 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 1,171,936 | 36,623 | 8,961,872 | 278,707 | 274,700 | 8,709.59 | 8,584.38 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 1,203,687 | 50,153.62 | 9,043,374 | 321,080 | 317,073 | 13,378.33 | 13,211.38 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 4,025,533 | 40,255.33 | 16,283,066 | 3,176,650 | 3,091,376 | 31,766.50 | 30,913.76 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 1,392,529 | 13,925.29 | 9,431,058 | 555,261 | 551,133 | 5,552.61 | 5,511.33 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 967,196 | 967,196 | 8,558,392 | 131,367 | 127,239 | 131,367 | 127,239 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 1,210,186 | 37,818.31 | 9,056,372 | 314,727 | 310,720 | 9,835.22 | 9,710 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 1,175,369 | 1,175,369 | 8,982,738 | 339,641 | 254,479 | 339,641 | 254,479 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 1,217,068 | 1,217,068 | 9,066,136 | 381,340 | 296,178 | 381,340 | 296,178 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 1,187,074 | 47,482.96 | 9,020,148 | 349,697 | 345,569 | 13,987.88 | 13,822.76 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 1,237,841 | 49,513.64 | 9,111,682 | 356,978 | 352,971 | 14,279.12 | 14,118.84 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,210,265 | 1,210,265 | 9,058,530 | 373,631 | 288,469 | 373,631 | 288,469 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 1,012,264 | 1,012,264 | 8,662,528 | 175,630 | 90,468 | 175,630 | 90,468 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 846,123 | 846,123 | 8,316,246 | 11,909 | 7,781 | 11,909 | 7,781 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 1,178,967 | 1,178,967 | 8,991,934 | 342,371 | 257,209 | 342,371 | 257,209 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 1,219,455 | 1,219,455 | 9,072,910 | 383,320 | 298,158 | 383,320 | 298,158 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 1,212,333 | 1,212,333 | 9,058,666 | 375,737 | 290,575 | 375,737 | 290,575 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 1,011,020 | 1,011,020 | 8,656,040 | 174,885 | 89,723 | 174,885 | 89,723 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,270,258 | 12,702.58 | 9,166,516 | 436,025 | 431,897 | 4,360.25 | 4,318.97 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 1,267,532 | 12,675.32 | 9,169,064 | 432,344 | 428,216 | 4,323.44 | 4,282.16 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 1,191,075 | 11,910.75 | 9,004,150 | 356,880 | 352,752 | 3,568.80 | 3,527.52 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,190,689 | 11,906.89 | 9,021,378 | 355,444 | 351,316 | 3,554.44 | 3,513.16 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 7,557,866 | 75,578.66 | 21,735,732 | 6,722,585 | 6,636,688 | 67,225.85 | 66,366.88 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,340,067 | 104,377.09 | 13,300,134 | 2,504,901 | 2,419,394 | 78,278.16 | 75,606.06 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 858,991 | 858,991 | 8,367,982 | 20,471 | 16,364 | 20,471 | 16,364 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 858,104 | 858,104 | 8,366,208 | 19,584 | 15,477 | 19,584 | 15,477 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 950,405 | 316,801.67 | 8,564,810 | 100,118 | 95,755 | 33,372.67 | 31,918.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 963,260 | 963,260 | 8,730,520 | 108,128 | 103,621 | 108,128 | 103,621 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 1,391,622 | 53,523.92 | 9,447,244 | 425,181 | 420,474 | 16,353.12 | 16,172.08 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 1,352,155 | 67,607.75 | 9,500,310 | 401,238 | 396,295 | 20,061.90 | 19,814.75 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 1,269,034 | 84,602.27 | 9,248,068 | 345,887 | 341,174 | 23,059.13 | 22,744.93 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 1,211,501 | 12,115.01 | 9,055,002 | 376,332 | 372,104 | 3,763.32 | 3,721.04 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,133,158 | 11,331.58 | 8,902,316 | 297,951 | 293,723 | 2,979.51 | 2,937.23 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 1,188,109 | 1,188,109 | 9,010,218 | 351,372 | 265,865 | 351,372 | 265,865 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 878,579 | 878,579 | 8,377,158 | 41,812 | 37,705 | 41,812 | 37,705 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 1,110,341 | 34,698.16 | 9,350,682 | 251,425 | 247,197 | 7,857.03 | 7,724.91 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 857,330 | 857,330 | 8,346,660 | 20,497 | 16,390 | 20,497 | 16,390 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 1,065,600 | 33,300 | 9,261,200 | 222,177 | 217,949 | 6,943.03 | 6,810.91 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 855,955 | 855,955 | 8,343,910 | 19,583 | 15,476 | 19,583 | 15,476 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,183,675 | 1,183,675 | 9,005,350 | 346,900 | 261,393 | 346,900 | 261,393 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 2,491,705 | 77,865.78 | 12,119,410 | 1,632,732 | 1,547,225 | 51,022.88 | 48,350.78 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 1,223,622 | 1,223,622 | 9,085,244 | 386,847 | 301,340 | 386,847 | 301,340 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 848,605 | 848,605 | 8,323,210 | 13,267 | 8,915 | 13,267 | 8,915 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 1,215,130 | 12,151.30 | 9,048,260 | 380,973 | 376,745 | 3,809.73 | 3,767.45 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,036,426 | 32,388.31 | 8,690,852 | 202,269 | 198,041 | 6,320.91 | 6,188.78 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 1,210,767 | 12,107.67 | 9,039,534 | 376,610 | 372,382 | 3,766.10 | 3,723.82 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 1,209,298 | 12,092.98 | 9,054,596 | 374,091 | 369,863 | 3,740.91 | 3,698.63 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 874,763 | 874,763 | 8,367,526 | 38,009 | 33,902 | 38,009 | 33,902 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 848,497 | 848,497 | 8,312,994 | 13,254 | 8,902 | 13,254 | 8,902 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 863,093 | 863,093 | 8,392,186 | 22,044 | 17,937 | 22,044 | 17,937 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 857,840 | 857,840 | 8,381,680 | 19,267 | 15,039 | 19,267 | 15,039 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 1,242,858 | 1,242,858 | 9,113,716 | 406,642 | 319,843 | 406,642 | 319,843 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 1,104,524 | 34,516.38 | 8,827,048 | 211,143 | 206,795 | 6,598.22 | 6,462.34 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 1,133,872 | 47,244.67 | 8,903,744 | 251,005 | 246,778 | 10,458.54 | 10,282.42 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 4,077,023 | 40,770.23 | 16,386,046 | 3,228,140 | 3,142,400 | 32,281.40 | 31,424 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 1,334,787 | 13,347.87 | 9,315,574 | 497,519 | 493,291 | 4,975.19 | 4,932.91 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 892,980 | 892,980 | 8,409,960 | 57,151 | 52,923 | 57,151 | 52,923 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 1,145,462 | 35,795.69 | 8,926,924 | 249,978 | 245,541 | 7,811.81 | 7,673.16 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 1,181,850 | 1,181,850 | 8,995,700 | 346,122 | 260,615 | 346,122 | 260,615 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 1,221,797 | 1,221,797 | 9,075,594 | 386,069 | 300,562 | 386,069 | 300,562 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 1,123,047 | 44,921.88 | 8,892,094 | 285,670 | 281,442 | 11,426.80 | 11,257.68 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 1,170,151 | 46,806.04 | 8,976,302 | 288,995 | 284,647 | 11,559.80 | 11,385.88 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,218,787 | 1,218,787 | 9,075,574 | 382,012 | 296,505 | 382,012 | 296,505 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 939,044 | 939,044 | 8,516,088 | 102,269 | 16,762 | 102,269 | 16,762 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 846,822 | 846,822 | 8,317,644 | 12,608 | 8,135 | 12,608 | 8,135 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 1,188,096 | 1,188,096 | 9,010,192 | 351,359 | 265,852 | 351,359 | 265,852 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 1,226,678 | 1,226,678 | 9,087,356 | 390,402 | 304,895 | 390,402 | 304,895 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 1,223,211 | 1,223,211 | 9,080,422 | 386,474 | 300,967 | 386,474 | 300,967 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 937,800 | 937,800 | 8,509,600 | 101,524 | 16,017 | 101,524 | 16,017 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,211,689 | 12,116.89 | 9,049,378 | 377,456 | 373,228 | 3,774.56 | 3,732.28 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 1,208,963 | 12,089.63 | 9,051,926 | 373,775 | 369,547 | 3,737.75 | 3,695.47 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 1,132,506 | 11,325.06 | 8,887,012 | 298,311 | 294,083 | 2,983.11 | 2,940.83 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,132,120 | 11,321.20 | 8,904,240 | 296,875 | 292,647 | 2,968.75 | 2,926.47 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 2,451,268 | 76,602.12 | 12,038,536 | 1,592,317 | 1,506,622 | 49,759.91 | 47,081.94 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 1,156,500 | 1,156,500 | 8,951,000 | 319,874 | 234,179 | 319,874 | 234,179 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 1,037,651 | 1,037,651 | 8,713,302 | 201,025 | 115,330 | 201,025 | 115,330 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 847,852 | 847,852 | 8,321,704 | 12,664 | 8,536 | 12,664 | 8,536 |
| rtree | retained | 100 | len | 1 / call | 1 | 847,763 | 847,763 | 8,311,526 | 12,670 | 8,542 | 12,670 | 8,542 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,928,859 | 39,288.59 | 16,089,718 | 3,080,605 | 2,995,303 | 30,806.05 | 29,953.03 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,961,786 | 61,305.81 | 11,059,572 | 1,102,835 | 1,017,140 | 34,463.59 | 31,785.62 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 1,036,593 | 1,036,593 | 8,735,186 | 198,755 | 113,060 | 198,755 | 113,060 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 1,036,593 | 1,036,593 | 8,735,186 | 198,755 | 113,060 | 198,755 | 113,060 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 937,860 | 937,860 | 8,513,720 | 101,234 | 15,539 | 101,234 | 15,539 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 939,051 | 939,051 | 8,540,102 | 101,213 | 15,518 | 101,213 | 15,518 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 1,035,402 | 1,035,402 | 8,708,804 | 198,776 | 113,081 | 198,776 | 113,081 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 943,605 | 943,605 | 8,583,210 | 104,321 | 100,049 | 104,321 | 100,049 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 939,061 | 939,061 | 8,574,122 | 100,766 | 96,494 | 100,766 | 96,494 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 1,094,707 | 10,947.07 | 8,887,414 | 256,010 | 251,738 | 2,560.10 | 2,517.38 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 1,019,138 | 10,191.38 | 8,736,276 | 180,441 | 176,169 | 1,804.41 | 1,761.69 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 1,018,781 | 10,187.81 | 8,735,562 | 180,084 | 175,812 | 1,800.84 | 1,758.12 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 1,401,750 | 14,017.50 | 9,501,500 | 563,053 | 558,781 | 5,630.53 | 5,587.81 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 1,000,009 | 10,000.09 | 8,698,018 | 161,312 | 157,040 | 1,613.12 | 1,570.40 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 945,693 | 945,693 | 8,587,386 | 107,015 | 102,743 | 107,015 | 102,743 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 937,038 | 937,038 | 8,570,076 | 99,202 | 94,930 | 99,202 | 94,930 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 988,141 | 988,141 | 8,672,282 | 129,164 | 124,892 | 129,164 | 124,892 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 2,438,525 | 76,203.91 | 12,013,050 | 1,579,554 | 1,493,538 | 49,361.06 | 46,673.06 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 1,313,587 | 1,313,587 | 9,265,174 | 476,819 | 390,924 | 476,819 | 390,924 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 1,197,200 | 1,197,200 | 9,032,400 | 360,432 | 274,537 | 360,432 | 274,537 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 848,499 | 848,499 | 8,322,998 | 13,162 | 8,810 | 13,162 | 8,810 |
| rtree | stable | 100 | len | 1 / call | 1 | 848,410 | 848,410 | 8,312,820 | 13,168 | 8,816 | 13,168 | 8,816 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,064,015 | 40,640.15 | 16,360,030 | 3,215,761 | 3,130,017 | 32,157.61 | 31,300.17 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 2,134,169 | 66,692.78 | 11,404,338 | 1,275,198 | 1,189,182 | 39,849.94 | 37,161.94 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 1,196,567 | 1,196,567 | 9,055,134 | 358,587 | 272,692 | 358,587 | 272,692 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 1,196,567 | 1,196,567 | 9,055,134 | 358,587 | 272,692 | 358,587 | 272,692 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 937,483 | 937,483 | 8,512,966 | 100,715 | 14,820 | 100,715 | 14,820 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 938,674 | 938,674 | 8,539,348 | 100,694 | 14,799 | 100,694 | 14,799 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 1,195,376 | 1,195,376 | 9,028,752 | 358,608 | 272,713 | 358,608 | 272,713 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 945,246 | 945,246 | 8,586,492 | 105,820 | 101,086 | 105,820 | 101,086 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 859,686 | 859,686 | 8,415,372 | 21,391 | 16,536 | 21,391 | 16,536 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 1,103,586 | 11,035.86 | 8,905,172 | 264,747 | 260,013 | 2,647.47 | 2,600.13 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 1,031,290 | 10,312.90 | 8,760,580 | 192,451 | 187,717 | 1,924.51 | 1,877.17 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 1,027,740 | 10,277.40 | 8,753,480 | 188,901 | 184,167 | 1,889.01 | 1,841.67 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,459,251 | 14,592.51 | 9,616,502 | 620,412 | 615,678 | 6,204.12 | 6,156.78 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 1,014,137 | 10,141.37 | 8,726,274 | 175,298 | 170,564 | 1,752.98 | 1,705.64 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 947,824 | 947,824 | 8,591,648 | 109,004 | 104,270 | 109,004 | 104,270 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 857,663 | 857,663 | 8,411,326 | 19,827 | 14,972 | 19,827 | 14,972 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 991,742 | 991,742 | 8,679,484 | 132,871 | 128,016 | 132,871 | 128,016 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 944,442 | 944,442 | 8,504,884 | 109,455 | 105,183 | 109,455 | 105,183 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 995,881 | 9,958.81 | 8,607,762 | 160,894 | 156,622 | 1,608.94 | 1,566.22 |
| set | retained | 100 | any-first | 1 / keys | 1 | 944,424 | 944,424 | 8,504,848 | 109,437 | 105,165 | 109,437 | 105,165 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 995,861 | 9,958.61 | 8,607,722 | 160,874 | 156,602 | 1,608.74 | 1,566.02 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,946,677 | 19,466.77 | 10,513,354 | 1,111,652 | 1,026,084 | 11,116.52 | 10,260.84 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,410,491 | 44,077.84 | 9,440,982 | 575,466 | 489,898 | 17,983.31 | 15,309.31 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 926,147 | 926,147 | 8,472,294 | 91,122 | 5,960 | 91,122 | 5,960 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 1,065,612 | 33,300.38 | 9,271,224 | 206,622 | 202,350 | 6,456.94 | 6,323.44 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 1,063,448 | 33,232.75 | 9,266,896 | 204,458 | 200,186 | 6,389.31 | 6,255.81 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 2,078,528 | 20,785.28 | 10,779,056 | 1,244,333 | 1,157,455 | 12,443.33 | 11,574.55 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 2,964,551 | 29,645.51 | 12,557,102 | 2,141,816 | 2,056,248 | 21,418.16 | 20,562.48 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 1,744,508 | 17,445.08 | 10,119,016 | 913,668 | 826,663 | 9,136.68 | 8,266.63 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,494,506 | 24,945.06 | 11,629,012 | 1,671,657 | 1,586,089 | 16,716.57 | 15,860.89 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,381,618 | 43,175.56 | 9,899,236 | 542,977 | 457,409 | 16,968.03 | 14,294.03 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,726,044 | 53,938.88 | 10,588,088 | 887,403 | 801,835 | 27,731.34 | 25,057.34 |
| set | retained | 100 | find-first | 1 / keys | 1 | 944,409 | 944,409 | 8,506,818 | 109,403 | 105,131 | 109,403 | 105,131 |
| set | retained | 100 | find-last | 100 / keys | 1 | 995,561 | 9,955.61 | 8,609,122 | 160,555 | 156,283 | 1,605.55 | 1,562.83 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 995,188 | 9,951.88 | 8,608,376 | 160,643 | 156,371 | 1,606.43 | 1,563.71 |
| set | retained | 100 | first | 1 / call | 1 | 944,810 | 944,810 | 8,509,620 | 109,785 | 105,513 | 109,785 | 105,513 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 994,010 | 9,940.10 | 8,606,020 | 159,853 | 155,581 | 1,598.53 | 1,555.81 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 994,777 | 9,947.77 | 8,615,554 | 160,544 | 156,272 | 1,605.44 | 1,562.72 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 2,961,647 | 29,616.47 | 12,551,294 | 2,126,516 | 2,039,459 | 21,265.16 | 20,394.59 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 1,065,166 | 33,286.44 | 9,260,332 | 206,271 | 201,999 | 6,445.97 | 6,312.47 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 1,046,805 | 32,712.66 | 9,223,610 | 203,403 | 199,131 | 6,356.34 | 6,222.84 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,406,151 | 43,942.22 | 9,948,302 | 547,199 | 461,631 | 17,099.97 | 14,425.97 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,750,742 | 54,710.69 | 10,637,484 | 891,790 | 806,222 | 27,868.44 | 25,194.44 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 1,026,543 | 1,026,543 | 8,691,086 | 189,909 | 104,341 | 189,909 | 104,341 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 1,743,701 | 17,437.01 | 10,121,402 | 912,823 | 825,818 | 9,128.23 | 8,258.18 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,490,999 | 24,909.99 | 11,625,998 | 1,667,221 | 1,581,653 | 16,672.21 | 15,816.53 |
| set | retained | 100 | is-empty | 1 / call | 1 | 847,641 | 847,641 | 8,321,282 | 12,559 | 8,431 | 12,559 | 8,431 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 956,165 | 38,246.60 | 8,540,330 | 121,034 | 116,762 | 4,841.36 | 4,670.48 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 995,887 | 9,958.87 | 8,609,774 | 161,730 | 157,458 | 1,617.30 | 1,574.58 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 957,483 | 29,921.34 | 8,532,966 | 123,326 | 119,054 | 3,853.94 | 3,720.44 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 966,408 | 30,200.25 | 8,568,816 | 131,201 | 126,929 | 4,100.03 | 3,966.53 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 1,003,179 | 10,031.79 | 8,632,358 | 168,946 | 164,674 | 1,689.46 | 1,646.74 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 960,524 | 30,016.38 | 8,547,048 | 126,291 | 122,019 | 3,946.59 | 3,813.09 |
| set | retained | 100 | last | 1 / call | 1 | 948,944 | 948,944 | 8,515,888 | 113,938 | 109,666 | 113,938 | 109,666 |
| set | retained | 100 | len | 1 / call | 1 | 847,555 | 847,555 | 8,311,110 | 12,568 | 8,440 | 12,568 | 8,440 |
| set | retained | 100 | new-empty | 1 / call | 1 | 1,092,599 | 1,092,599 | 8,801,198 | 258,461 | 171,814 | 258,461 | 171,814 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 3,224,166 | 100,755.19 | 13,076,332 | 2,367,842 | 2,282,274 | 73,995.06 | 71,321.06 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 3,205,759 | 100,179.97 | 13,037,518 | 2,350,607 | 2,265,039 | 73,456.47 | 70,782.47 |
| set | retained | 100 | populate | 100 / entry | 1 | 2,669,229 | 26,692.29 | 13,570,458 | 1,820,975 | 1,735,717 | 18,209.75 | 17,357.17 |
| set | retained | 100 | range-empty | 1 / call | 1 | 943,340 | 943,340 | 8,506,680 | 109,164 | 104,892 | 109,164 | 104,892 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 970,799 | 30,337.47 | 8,577,598 | 135,033 | 130,761 | 4,219.78 | 4,086.28 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 978,659 | 30,583.09 | 8,601,318 | 141,301 | 137,029 | 4,415.66 | 4,282.16 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 971,874 | 30,371.06 | 8,587,748 | 134,516 | 130,244 | 4,203.62 | 4,070.12 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 978,683 | 30,583.84 | 8,609,366 | 141,249 | 136,977 | 4,414.03 | 4,280.53 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 844,702 | 844,702 | 8,317,404 | 9,571 | 5,443 | 9,571 | 5,443 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 1,555,854 | 48,620.44 | 10,247,708 | 696,902 | 611,334 | 21,778.19 | 19,104.19 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 3,244,450 | 101,389.06 | 13,624,900 | 2,385,498 | 2,299,930 | 74,546.81 | 71,872.81 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,291,155 | 42,911.55 | 15,204,310 | 3,455,652 | 3,370,084 | 34,556.52 | 33,700.84 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 1,539,799 | 48,118.72 | 10,211,598 | 696,378 | 610,810 | 21,761.81 | 19,087.81 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 3,253,016 | 101,656.75 | 13,638,032 | 2,394,102 | 2,308,534 | 74,815.69 | 72,141.69 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,381,919 | 43,184.97 | 9,907,838 | 542,806 | 457,238 | 16,962.69 | 14,288.69 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,726,345 | 53,948.28 | 10,596,690 | 887,232 | 801,664 | 27,726 | 25,052 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 1,072,039 | 10,720.39 | 8,770,078 | 237,806 | 233,534 | 2,378.06 | 2,335.34 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 956,756 | 29,898.62 | 8,539,512 | 122,523 | 118,251 | 3,828.84 | 3,695.34 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 960,308 | 30,009.62 | 8,554,616 | 125,120 | 120,848 | 3,910 | 3,776.50 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 2,501,310 | 25,013.10 | 11,622,620 | 1,670,565 | 1,583,560 | 16,705.65 | 15,835.60 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 5,656,339 | 28,281.69 | 24,580,678 | 4,008,835 | 3,837,699 | 20,044.17 | 19,188.49 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 951,818 | 951,818 | 8,519,636 | 116,575 | 112,072 | 116,575 | 112,072 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 1,006,834 | 10,068.34 | 8,629,668 | 171,591 | 167,088 | 1,715.91 | 1,670.88 |
| set | stable | 100 | any-first | 1 / keys | 1 | 951,800 | 951,800 | 8,519,600 | 116,557 | 112,054 | 116,557 | 112,054 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 1,006,814 | 10,068.14 | 8,629,628 | 171,571 | 167,068 | 1,715.71 | 1,670.68 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,136,650 | 21,366.50 | 10,893,300 | 1,301,368 | 1,215,607 | 13,013.68 | 12,156.07 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,595,698 | 49,865.56 | 9,811,396 | 760,416 | 674,655 | 23,763 | 21,082.97 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 927,479 | 927,479 | 8,474,958 | 92,187 | 6,815 | 92,187 | 6,815 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 1,203,193 | 37,599.78 | 9,546,386 | 344,067 | 339,585 | 10,752.09 | 10,612.03 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 1,201,029 | 37,532.16 | 9,542,058 | 341,903 | 337,421 | 10,684.47 | 10,544.41 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 2,042,626 | 20,426.26 | 10,707,252 | 1,208,431 | 1,121,050 | 12,084.31 | 11,210.50 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 3,244,456 | 32,444.56 | 13,116,912 | 2,421,600 | 2,335,671 | 24,216 | 23,356.71 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 1,902,912 | 19,029.12 | 10,435,824 | 1,072,072 | 984,712 | 10,720.72 | 9,847.12 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,155,582 | 31,555.82 | 12,951,164 | 2,332,612 | 2,246,683 | 23,326.12 | 22,466.83 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,667,051 | 52,095.34 | 10,470,102 | 828,153 | 742,392 | 25,879.78 | 23,199.75 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 1,843,237 | 57,601.16 | 10,822,474 | 1,004,339 | 918,578 | 31,385.59 | 28,705.56 |
| set | stable | 100 | find-first | 1 / keys | 1 | 951,785 | 951,785 | 8,521,570 | 116,523 | 112,020 | 116,523 | 112,020 |
| set | stable | 100 | find-last | 100 / keys | 1 | 1,006,514 | 10,065.14 | 8,631,028 | 171,252 | 166,749 | 1,712.52 | 1,667.49 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 1,006,141 | 10,061.41 | 8,630,282 | 171,340 | 166,837 | 1,713.40 | 1,668.37 |
| set | stable | 100 | first | 1 / call | 1 | 952,186 | 952,186 | 8,524,372 | 116,905 | 112,402 | 116,905 | 112,402 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 1,004,727 | 10,047.27 | 8,627,454 | 170,570 | 165,946 | 1,705.70 | 1,659.46 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 1,005,494 | 10,054.94 | 8,636,988 | 171,261 | 166,637 | 1,712.61 | 1,666.37 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 3,218,236 | 32,182.36 | 13,064,472 | 2,383,105 | 2,295,703 | 23,831.05 | 22,957.03 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 1,202,747 | 37,585.84 | 9,535,494 | 343,716 | 339,234 | 10,741.12 | 10,601.06 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 1,184,386 | 37,012.06 | 9,498,772 | 340,848 | 336,366 | 10,651.50 | 10,511.44 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,691,343 | 52,854.47 | 10,518,686 | 832,255 | 746,494 | 26,007.97 | 23,327.94 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 1,866,667 | 58,333.34 | 10,869,334 | 1,007,579 | 921,818 | 31,486.84 | 28,806.81 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 1,193,525 | 1,193,525 | 9,025,050 | 356,634 | 270,873 | 356,634 | 270,873 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 1,909,099 | 19,090.99 | 10,452,198 | 1,078,221 | 990,861 | 10,782.21 | 9,908.61 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,146,710 | 31,467.10 | 12,937,420 | 2,322,811 | 2,236,882 | 23,228.11 | 22,368.82 |
| set | stable | 100 | is-empty | 1 / call | 1 | 848,632 | 848,632 | 8,323,264 | 13,309 | 8,957 | 13,309 | 8,957 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 964,083 | 38,563.32 | 8,556,166 | 128,952 | 124,328 | 5,158.08 | 4,973.12 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 1,006,604 | 10,066.04 | 8,631,208 | 172,447 | 167,823 | 1,724.47 | 1,678.23 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 965,401 | 30,168.78 | 8,548,802 | 131,244 | 126,620 | 4,101.38 | 3,956.88 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 974,918 | 30,466.19 | 8,585,836 | 139,711 | 134,983 | 4,365.97 | 4,218.22 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 1,014,047 | 10,140.47 | 8,654,094 | 179,814 | 175,086 | 1,798.14 | 1,750.86 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 968,633 | 30,269.78 | 8,563,266 | 134,400 | 129,672 | 4,200 | 4,052.25 |
| set | stable | 100 | last | 1 / call | 1 | 876,517 | 876,517 | 8,371,034 | 41,370 | 36,642 | 41,370 | 36,642 |
| set | stable | 100 | len | 1 / call | 1 | 848,546 | 848,546 | 8,313,092 | 13,318 | 8,966 | 13,318 | 8,966 |
| set | stable | 100 | new-empty | 1 / call | 1 | 1,243,988 | 1,243,988 | 9,103,976 | 409,850 | 322,904 | 409,850 | 322,904 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 3,548,148 | 110,879.62 | 13,724,296 | 2,691,688 | 2,605,927 | 84,115.25 | 81,435.22 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 3,521,084 | 110,033.88 | 13,668,168 | 2,665,796 | 2,580,035 | 83,306.12 | 80,626.09 |
| set | stable | 100 | populate | 100 / entry | 1 | 3,075,615 | 30,756.15 | 14,383,230 | 2,227,361 | 2,141,637 | 22,273.61 | 21,416.37 |
| set | stable | 100 | range-empty | 1 / call | 1 | 870,480 | 870,480 | 8,360,960 | 36,304 | 31,680 | 36,304 | 31,680 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 979,495 | 30,609.22 | 8,594,990 | 143,729 | 139,105 | 4,491.53 | 4,347.03 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 987,971 | 30,874.09 | 8,619,942 | 150,613 | 145,885 | 4,706.66 | 4,558.91 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 980,576 | 30,643 | 8,605,152 | 143,218 | 138,594 | 4,475.56 | 4,331.06 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 987,105 | 30,847.03 | 8,626,210 | 149,671 | 144,943 | 4,677.22 | 4,529.47 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 845,492 | 845,492 | 8,318,984 | 10,361 | 5,888 | 10,361 | 5,888 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,788,162 | 55,880.06 | 10,712,324 | 929,074 | 843,313 | 29,033.56 | 26,353.53 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 3,568,432 | 111,513.50 | 14,272,864 | 2,709,344 | 2,623,583 | 84,667 | 81,986.97 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,765,609 | 47,656.09 | 16,153,218 | 3,929,849 | 3,844,088 | 39,298.49 | 38,440.88 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,772,107 | 55,378.34 | 10,676,214 | 928,550 | 842,789 | 29,017.19 | 26,337.16 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 3,576,998 | 111,781.19 | 14,285,996 | 2,717,948 | 2,632,187 | 84,935.88 | 82,255.84 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,667,352 | 52,104.75 | 10,478,704 | 827,982 | 742,221 | 25,874.44 | 23,194.41 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 1,843,538 | 57,610.56 | 10,831,076 | 1,004,168 | 918,407 | 31,380.25 | 28,700.22 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 1,082,756 | 10,827.56 | 8,791,512 | 248,523 | 243,899 | 2,485.23 | 2,438.99 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 964,674 | 30,146.06 | 8,555,348 | 130,441 | 125,817 | 4,076.28 | 3,931.78 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 968,417 | 30,263.03 | 8,570,834 | 133,229 | 128,501 | 4,163.41 | 4,015.66 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 2,653,517 | 26,535.17 | 11,927,034 | 1,822,772 | 1,735,412 | 18,227.72 | 17,354.12 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 6,534,000 | 32,670 | 26,336,000 | 4,886,254 | 4,714,396 | 24,431.27 | 23,571.98 |

## Bloom filter observations

The fixture uses 12 bits per configured item and seed 0. Each row queries 4,096 deterministic keys absent from the inserted set. An independent hash/bit model verifies the membership outputs and reported filter information. Raw 0/1 observations remain in `steps.csv` and `api.json.gz`. This is an observed rate for this fixture, not a false-positive guarantee for other distributions or an exact set size. Repeated deterministic trials are not independent random samples.

| Placement | Configured capacity | Trial | Absent probes | False positives | Observed rate |
|---|---:|---:|---:|---:|---:|
| retained | 100 | 1 | 4,096 | 12 | 0.2930% |
| stable | 100 | 1 | 4,096 | 12 | 0.2930% |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| append-log | retained | 100 | append_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | append_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | first_position | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_all_false | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_all_true | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_any_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_any_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_find_middle | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_find_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_from_end | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_from_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_read_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_remaining | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_size_hint | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_try_fold_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_try_next32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | next_position | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| append-log | retained | 100 | prune_before_budget256 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_budget32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_noop | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_end | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_tail32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | append_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | append_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | first_position | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_all_false | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_all_true | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_any_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_any_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_find_middle | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_find_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_from_end | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_from_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_read_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_remaining | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_size_hint | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_try_fold_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_try_next32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | next_position | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 24,320 (4,352) |
| append-log | stable | 100 | prune_before_budget256 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_budget32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_noop | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_end | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_tail32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| blob | retained | 100 | append_byte | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | append_chunk16000 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 54,528 (16,384) |
| blob | retained | 100 | append_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | builder_stats | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk16000 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk4096 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_prefix64 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_eof | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_middle128 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_past_eof | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish_idempotent | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,712 → 38,144 (18,432) |
| blob | retained | 100 | read_range_chunk_boundary128 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_eof | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_first64 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_middle128 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_past_eof | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | stats | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | append_byte | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | append_chunk16000 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 54,528 (16,384) |
| blob | stable | 100 | append_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | builder_stats | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk16000 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk4096 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_prefix64 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_eof | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_middle128 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_past_eof | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish_idempotent | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 38,144 (18,432) |
| blob | stable | 100 | read_range_chunk_boundary128 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_eof | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_first64 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_middle128 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_past_eof | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | stats | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| bloom-filter | retained | 100 | capacity | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | clear | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | extend_duplicates32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | extend_new32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | info | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_after_clear | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_duplicate_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | is_empty_cleared | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | is_empty_populated | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | new_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 25,088 (512) |
| bloom-filter | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,712 → 24,576 (4,864) |
| bloom-filter | retained | 100 | with_config | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,576 → 25,088 (512) |
| bloom-filter | stable | 100 | capacity | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | clear | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | extend_duplicates32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | extend_new32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | info | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_after_clear | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_duplicate_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | is_empty_cleared | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | is_empty_populated | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | new_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 25,088 (512) |
| bloom-filter | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 24,576 (4,864) |
| bloom-filter | stable | 100 | with_config | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 25,088 (512) |
| cell | retained | 100 | edit_each_byte | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | get | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,200 → 19,456 (256) |
| cell | retained | 100 | replace_grow | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | replace_same_size | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,456 → 19,200 (-256) |
| cell | retained | 100 | set_grow | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_same_size | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_shrink | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | edit_each_byte | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | get | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 19,456 (256) |
| cell | stable | 100 | replace_grow | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | replace_same_size | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,200 (-256) |
| cell | stable | 100 | set_grow | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_same_size | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_shrink | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| deque | retained | 100 | back | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | front | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_false | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_true | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_middle | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_end | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_read_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_remaining | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_size_hint | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_fold_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_next32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| deque | retained | 100 | push_back_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_back_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_end | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_tail32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget256 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | back | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | front | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_false | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_true | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_middle | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_end | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_read_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_remaining | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_size_hint | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_fold_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_next32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 24,320 (4,352) |
| deque | stable | 100 | push_back_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_back_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_end | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_tail32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget256 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| hash-map | retained | 100 | all_false | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | all_true | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | any_false | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | any_true | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | clear_all_bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 23,552 (-13,312) |
| hash-map | retained | 100 | clear_step32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | contains_key_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | contains_key_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | cursor_keys_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | cursor_values_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | edit_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | edit_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates1 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates16 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates4 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates64 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new1 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new16 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new4 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new64 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | find_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | find_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | fold_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | for_each_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_key_value_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_key_value_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | keys_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | keys_try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | new_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 37,376 (512) |
| hash-map | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,200 → 36,864 (17,664) |
| hash-map | retained | 100 | put_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | put_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | remove_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | remove_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | replace_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | replace_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | storage | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | swap_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | swap_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | take_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | take_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_next_key_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | upsert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | upsert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | values_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | values_try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | all_false | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | all_true | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | any_false | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | any_true | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | clear_all_bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 23,552 (-13,312) |
| hash-map | stable | 100 | clear_step32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | contains_key_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | contains_key_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | cursor_keys_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | cursor_values_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | edit_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | edit_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates1 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates16 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates4 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates64 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new1 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new16 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new4 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new64 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | find_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | find_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | fold_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | for_each_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_key_value_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_key_value_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | keys_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | keys_try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | new_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 37,376 (512) |
| hash-map | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,864 (17,664) |
| hash-map | stable | 100 | put_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | put_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | remove_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | remove_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | replace_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | replace_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | storage | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | swap_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | swap_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | take_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | take_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_next_key_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | upsert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | upsert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | values_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | values_try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | all_false | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | all_true | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | any_false | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | any_true | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | clear_all_bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 23,552 (-13,312) |
| hash-set | retained | 100 | clear_step32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_miss_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates1 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates16 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates4 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates64 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new1 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new16 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new4 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new64 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | find_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | find_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | fold_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | for_each_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_new_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | new_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 37,376 (512) |
| hash-set | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,200 → 36,864 (17,664) |
| hash-set | retained | 100 | remove_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | remove_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | storage | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | take_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | take_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | try_extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | all_false | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | all_true | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | any_false | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | any_true | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | clear_all_bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 23,552 (-13,312) |
| hash-set | stable | 100 | clear_step32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_miss_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates1 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates16 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates4 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates64 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new1 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new16 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new4 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new64 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | find_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | find_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | fold_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | for_each_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_new_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | new_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 37,376 (512) |
| hash-set | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,864 (17,664) |
| hash-set | stable | 100 | remove_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | remove_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | storage | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | take_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | take_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | try_extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| history-ring | retained | 100 | capacity | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_all_false | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_all_true | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_any_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_any_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_find_middle | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_find_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_from_end | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_from_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_read_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_remaining | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_size_hint | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_try_fold_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_try_next32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | next_sequence | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | oldest_sequence | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| history-ring | retained | 100 | push_overwrite_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | push_overwrite_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_end | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_tail32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | capacity | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_all_false | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_all_true | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_any_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_any_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_find_middle | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_find_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_from_end | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_from_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_read_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_remaining | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_size_hint | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_try_fold_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_try_next32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | next_sequence | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | oldest_sequence | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 24,320 (4,352) |
| history-ring | stable | 100 | push_overwrite_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | push_overwrite_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_end | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_middle32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_tail32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| map | retained | 100 | all_false_first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | all_true_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | any_first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | any_miss_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | clear_all_bounded1024 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 20,224 (-11,776) |
| map | retained | 100 | clear_budget32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 28,928 (-3,072) |
| map | retained | 100 | collect_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | contains_key_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | contains_key_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | copied | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 46,336 (14,336) |
| map | retained | 100 | copy_into_all_bounded1024 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,512 → 46,336 (13,824) |
| map | retained | 100 | cursor_keys_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | cursor_values_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | edit_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | edit_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_existing32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_new32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 35,072 (3,072) |
| map | retained | 100 | filter_map_half | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 41,728 (9,728) |
| map | retained | 100 | filter_map_into_all_bounded1024 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,512 → 41,728 (9,216) |
| map | retained | 100 | find_first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_last | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_middle | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_miss_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | fold | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | for_each | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | from_iter | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 44,800 (12,800) |
| map | retained | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_key_value_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_key_value_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | insert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_from_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_from_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_range_rev_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_range_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_rev_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_rev_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | last | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | new | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,512 (512) |
| map | retained | 100 | pop_first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | pop_last | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,712 → 32,000 (12,288) |
| map | retained | 100 | put_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | put_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | range_rev_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | range_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_keys_rev_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_keys_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_page_rev_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_page_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | remove_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | remove_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | replace_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | replace_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | retain_all_bounded1024 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 28,928 (-3,072) |
| map | retained | 100 | retain_budget32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 30,464 (-1,536) |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | storage | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | swap_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | swap_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_entry_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_entry_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_extend_new32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 35,072 (3,072) |
| map | retained | 100 | try_fold_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_fold_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_next_key_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | upsert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | upsert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | all_false_first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | all_true_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | any_first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | any_miss_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | clear_all_bounded1024 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 20,224 (-11,776) |
| map | stable | 100 | clear_budget32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 28,928 (-3,072) |
| map | stable | 100 | collect_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | contains_key_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | contains_key_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | copied | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 46,336 (14,336) |
| map | stable | 100 | copy_into_all_bounded1024 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 46,336 (13,824) |
| map | stable | 100 | cursor_keys_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | cursor_values_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | edit_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | edit_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_existing32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_mixed32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_new32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 35,072 (3,072) |
| map | stable | 100 | filter_map_half | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 41,728 (9,728) |
| map | stable | 100 | filter_map_into_all_bounded1024 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 41,728 (9,216) |
| map | stable | 100 | find_first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_last | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_middle | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_miss_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | fold | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | for_each | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | from_iter | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 44,800 (12,800) |
| map | stable | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_key_value_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_key_value_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | insert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_from_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_from_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_range_rev_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_range_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_rev_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_rev_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | last | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | new | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,512 (512) |
| map | stable | 100 | pop_first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | pop_last | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 32,000 (12,288) |
| map | stable | 100 | put_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | put_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | range_rev_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | range_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_keys_rev_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_keys_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_page_rev_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_page_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | remove_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | remove_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | replace_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | replace_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | retain_all_bounded1024 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 28,928 (-3,072) |
| map | stable | 100 | retain_budget32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 30,464 (-1,536) |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | storage | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | swap_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | swap_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_entry_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_entry_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_extend_new32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 35,072 (3,072) |
| map | stable | 100 | try_fold_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_fold_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_next_key_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | upsert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | upsert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_try_next_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| node-store | retained | 100 | contains-batch | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | contains-missing | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | contains-single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-batch | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-batch | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-missing | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | get-single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-try-next | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | insert-batch | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 37,120 (3,072) |
| node-store | retained | 100 | insert-single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | is-empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-after-last | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-middle | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-ids-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next-id | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 20,224 → 34,048 (13,824) |
| node-store | retained | 100 | remove-batch | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 29,440 (-4,608) |
| node-store | retained | 100 | remove-missing | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | remove-single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 32,512 (-1,536) |
| node-store | retained | 100 | scan-after-last | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-after-removed | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | scan-middle | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-256 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-prefix | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-zero | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | contains-batch | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | contains-missing | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | contains-single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-batch | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-batch | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-missing | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | get-single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-try-next | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | insert-batch | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 37,120 (3,072) |
| node-store | stable | 100 | insert-single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | is-empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-after-last | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-middle | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-ids-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next-id | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 20,224 → 34,048 (13,824) |
| node-store | stable | 100 | remove-batch | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 29,440 (-4,608) |
| node-store | stable | 100 | remove-missing | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | remove-single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 32,512 (-1,536) |
| node-store | stable | 100 | scan-after-last | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-after-removed | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | scan-middle | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-256 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-prefix | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-zero | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| radix-map | retained | 100 | clear_all_bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 41,472 (-4,096) |
| radix-map | retained | 100 | clear_step32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | contains_key_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | contains_key_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_longest_prefix | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_prefix_branching | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_prefix_continuation | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | corpus32_range | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 61,184 → 61,184 (0) |
| radix-map | retained | 100 | cursor_keys_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | cursor_values_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | edit_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_miss_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | insert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | insert_new_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 49,664 (4,096) |
| radix-map | retained | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | keys_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | keys_try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | last | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | longest_prefix_hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | longest_prefix_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | new_empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 46,080 (512) |
| radix-map | retained | 100 | page_first32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | page_seek75_next32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,712 → 45,568 (25,856) |
| radix-map | retained | 100 | prefix_iter_group | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | prefix_miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | prefix_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | put_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | put_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | range_iter_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | range_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | remove_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | remove_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | storage | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | swap_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | swap_new_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | take_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | take_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | try_next_key_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | values_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | retained | 100 | values_try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | clear_all_bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 41,472 (-4,096) |
| radix-map | stable | 100 | clear_step32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | contains_key_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | contains_key_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_longest_prefix | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_prefix_branching | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_prefix_continuation | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | corpus32_range | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 61,184 → 61,184 (0) |
| radix-map | stable | 100 | cursor_keys_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | cursor_values_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | edit_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_hit_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_miss_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | get_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | insert_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | insert_new_batch32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 49,664 (4,096) |
| radix-map | stable | 100 | insert_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | is_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | iter_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | iter_prefix32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | keys_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | keys_try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | last | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | longest_prefix_hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | longest_prefix_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | new_empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 46,080 (512) |
| radix-map | stable | 100 | page_first32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | page_seek75_next32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 45,568 (25,856) |
| radix-map | stable | 100 | prefix_iter_group | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | prefix_miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | prefix_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | put_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | put_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | range_iter_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | range_seek75_page32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | remove_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | remove_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | storage | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | swap_existing_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | swap_new_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | take_hit_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | take_miss_single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | try_next_key_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | values_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| radix-map | stable | 100 | values_try_next_full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 45,568 → 45,568 (0) |
| rtree | retained | 100 | insert-batch | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 33,024 (4,096) |
| rtree | retained | 100 | insert-duplicate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 29,952 (1,024) |
| rtree | retained | 100 | insert-single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | is-empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 19,712 → 28,928 (9,216) |
| rtree | retained | 100 | remove-batch | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 27,904 (-1,024) |
| rtree | retained | 100 | remove-budget-4096 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-budget-65536 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing-budget-1 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-single | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-boundary | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-page-node-budget | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-1 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-128 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-8 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-1 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-256 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-hit | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-window | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | insert-batch | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 33,024 (4,096) |
| rtree | stable | 100 | insert-duplicate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 29,952 (1,024) |
| rtree | stable | 100 | insert-single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | is-empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 28,928 (9,216) |
| rtree | stable | 100 | remove-batch | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 27,904 (-1,024) |
| rtree | stable | 100 | remove-budget-4096 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-budget-65536 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing-budget-1 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-single | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-boundary | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-page-node-budget | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-1 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-128 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-8 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-1 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-256 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-hit | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-window | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| set | retained | 100 | all-false-first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | all-true-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | any-first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | any-miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | clear-full-bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 20,480 (-9,216) |
| set | retained | 100 | clear-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | clear-zero | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | contains-hit-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | contains-miss-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | copied-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 40,704 (11,008) |
| set | retained | 100 | copy-into-full-bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 30,208 → 40,704 (10,496) |
| set | retained | 100 | difference-half-overlap | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 40,192 → 48,128 (7,936) |
| set | retained | 100 | difference-into-half-overlap-bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 40,704 → 48,128 (7,424) |
| set | retained | 100 | extend-existing-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | extend-new-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | find-first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | find-last | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | find-miss | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | first | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | fold-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | for-each-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | from-iter-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 40,704 (11,008) |
| set | retained | 100 | get-hit-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | get-miss-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | insert-existing-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | insert-new-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | insert-new-one | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | intersection-half-overlap | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 40,192 → 48,128 (7,936) |
| set | retained | 100 | intersection-into-half-overlap-bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 40,704 → 48,128 (7,424) |
| set | retained | 100 | is-empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-from-75pct-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-from-75pct-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | last | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | new-empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 30,208 (512) |
| set | retained | 100 | pop-first-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | pop-last-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 27,648 (-2,048) |
| set | retained | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 20,224 → 29,696 (9,472) |
| set | retained | 100 | range-empty | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | range-middle-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | range-reverse-middle-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-middle-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-reverse-middle-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-zero | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | remove-miss-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | remove-present-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | retain-even-full-bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 27,648 (-2,048) |
| set | retained | 100 | take-miss-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | take-present-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | try-extend-existing-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-extend-new-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | try-fold-full | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-next-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-next-reverse-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | union-half-overlap | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 40,192 → 54,272 (14,080) |
| set | retained | 100 | union-half-overlap-bounded | 1,077,215,232 → 1,077,215,232 (0) | 65,536 → 65,536 (0) | 40,704 → 54,272 (13,568) |
| set | stable | 100 | all-false-first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | all-true-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | any-first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | any-miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | clear-full-bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 20,480 (-9,216) |
| set | stable | 100 | clear-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | clear-zero | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | contains-hit-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | contains-miss-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | copied-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 40,704 (11,008) |
| set | stable | 100 | copy-into-full-bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 30,208 → 40,704 (10,496) |
| set | stable | 100 | difference-half-overlap | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 40,192 → 48,128 (7,936) |
| set | stable | 100 | difference-into-half-overlap-bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 40,704 → 48,128 (7,424) |
| set | stable | 100 | extend-existing-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | extend-new-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | find-first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | find-last | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | find-miss | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | first | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | fold-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | for-each-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | from-iter-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 40,704 (11,008) |
| set | stable | 100 | get-hit-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | get-miss-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | insert-existing-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | insert-new-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | insert-new-one | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | intersection-half-overlap | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 40,192 → 48,128 (7,936) |
| set | stable | 100 | intersection-into-half-overlap-bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 40,704 → 48,128 (7,424) |
| set | stable | 100 | is-empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-from-75pct-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-from-75pct-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | last | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | len | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | new-empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 30,208 (512) |
| set | stable | 100 | pop-first-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | pop-last-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 27,648 (-2,048) |
| set | stable | 100 | populate | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 20,224 → 29,696 (9,472) |
| set | stable | 100 | range-empty | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | range-middle-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | range-reverse-middle-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-middle-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-reverse-middle-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-zero | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | remove-miss-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | remove-present-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | retain-even-full-bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 27,648 (-2,048) |
| set | stable | 100 | take-miss-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | take-present-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | try-extend-existing-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-extend-new-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | try-fold-full | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-next-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-next-reverse-prefix-32 | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | union-half-overlap | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 40,192 → 54,272 (14,080) |
| set | stable | 100 | union-half-overlap-bounded | 1,077,215,232 → 1,077,215,232 (0) | 1,376,256 → 1,376,256 (0) | 40,704 → 54,272 (13,568) |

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
- Runner: `8044cb6b081440428cd03063c475518ca0405a62752f26dd11dbe1f43673e259`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `545ba7f7f90c698956b4c1d9042309f3059c2586a1f924195800ce55714aab42` (the stored gzip bytes); generator SHA-256: `dbeca839d4d68f23daf9ecf8408c826bdd4d919436be2eed336ced1bae0d8a9e`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Target | Bytes | SHA-256 |
|---|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | wasm64 | 1,049,675 | `ede52e4bffa69f168b9e721b6764bccff8accb247b4b3fcddd92662d6c746f05` |
| [append-log-stable](artifacts/append-log-stable.wasm) | wasm64 | 1,049,720 | `9aa5eb38e2c8a86d00594e203472213ffcd07232fd0777251a967cbeee967026` |
| [blob-retained](artifacts/blob-retained.wasm) | wasm64 | 1,000,955 | `12b7c6472494b50c3a27e5c74b7b9f9327f5affeb5b63ec831a0b1ea4b217c99` |
| [blob-stable](artifacts/blob-stable.wasm) | wasm64 | 1,000,979 | `b5ded2e929bd5e519d8355fcb6bb95c5a97234e610438ef930b0d887031b0e3c` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | wasm64 | 1,044,399 | `e3a5cdd578cbf83bfe74383d3a0cdadbc9282117b362c6ce484d6a2780aa6d66` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | wasm64 | 1,044,077 | `3e9f07b68d5c1b8b8a614d81cecbd36e77faff64ff603ee663786d54542335a8` |
| [cell-retained](artifacts/cell-retained.wasm) | wasm64 | 1,000,083 | `33fe71c758a6b276d25b2abdaf345988a5dbcff4a7516c581474b4fe6b67dde2` |
| [cell-stable](artifacts/cell-stable.wasm) | wasm64 | 1,000,128 | `bc51333a1080fde58e6d70713dd8dc24e780d786dab1a3fe1de4b10aba3c6b9d` |
| [deque-retained](artifacts/deque-retained.wasm) | wasm64 | 1,049,228 | `9ab9f7e0e40dccd99bcd4555a5bb9ac95560b574514894cd65c893d4059d4d21` |
| [deque-stable](artifacts/deque-stable.wasm) | wasm64 | 1,049,273 | `f8ed667a220cdbe3675e7115f0d28684074d60e882c597ff6efb0e552f588b3a` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | wasm64 | 1,124,753 | `6fccbbc91bc059a329b119b5240b919912d5a1a17d59a6637ca142c383788fab` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | wasm64 | 1,124,806 | `7cd80e55684e5bdd0ad5f473045a61565f9d6082abdd0863d4e05a74d2445c84` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | wasm64 | 1,102,875 | `5dec01d5589041652e13ee958815622363642e05be7cf6a6be33419ae7204dc1` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | wasm64 | 1,102,928 | `30384f73d65a5cfcdb1edd96826e682d9be5ded90b10a50909e7f7c65ce90766` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | wasm64 | 1,045,967 | `8159318b9d6992fa3c603fcf9f479ff1d66851e3e929fdf07adc03b4df8be820` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | wasm64 | 1,046,012 | `8c605dc9ac53007ec0d8b397e531b331f997148ab5fec6c4c2feab0d29602199` |
| [map-retained](artifacts/map-retained.wasm) | wasm64 | 1,291,583 | `5782d4d5161d6e7e116e1367ee78b4957dc68de8658392b8bbf79e5ee7172d50` |
| [map-stable](artifacts/map-stable.wasm) | wasm64 | 1,290,417 | `53fba16693d4b7a95076fd11965ebf15d3792b181c297d5285fa00219abd2a2e` |
| [node-store-retained](artifacts/node-store-retained.wasm) | wasm64 | 1,113,909 | `559ba4b67998839a41cc8e692f7375523f916d40f9670b4eb2fe006bf5f0e733` |
| [node-store-stable](artifacts/node-store-stable.wasm) | wasm64 | 1,113,964 | `41b10d456dd7e40df521275f329fcbfa8a5235ec526f52f3ae69e7379703ea65` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | wasm64 | 1,109,112 | `e5247edb8b61e83ac3e3bc250417ae5407285ebab457fe0cc733cd25c9cf0f6d` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | wasm64 | 1,109,165 | `59b17b0596abd5b682bb438acb12d16b953f7006d2bf63c9032ff2fc2c8b6371` |
| [rtree-retained](artifacts/rtree-retained.wasm) | wasm64 | 1,027,932 | `3401629a8da4110f54020558450656ce314dbbf78165b99823b1f251ada83179` |
| [rtree-stable](artifacts/rtree-stable.wasm) | wasm64 | 1,027,956 | `3b8b2b297ee0b9f5dff3e5cc04ee23f05c767b7da275796f3c27f2da1c7e3f96` |
| [set-retained](artifacts/set-retained.wasm) | wasm64 | 1,214,664 | `138bd6db569b4ba944424666ee2de739630258996140591461d5ee5e483c42d0` |
| [set-stable](artifacts/set-stable.wasm) | wasm64 | 1,215,235 | `c4cb922a8f9f35e1c9fe37780055ec56dc467b499dbf746504f940f957e8ffbf` |
