# cdk-rsx collection API benchmark — 2026-10-18 22:14:57 UTC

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 1,211,601 | 37,862.53 | 9,559,202 | 352,881 | 267,345 | 11,027.53 | 8,354.53 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 1,016,080 | 1,016,080 | 8,670,160 | 179,326 | 93,790 | 179,326 | 93,790 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 848,861 | 848,861 | 8,335,722 | 12,666 | 8,517 | 12,666 | 8,517 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,029,082 | 32,158.81 | 9,188,164 | 170,032 | 166,025 | 5,313.50 | 5,188.28 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 931,291 | 931,291 | 8,494,582 | 94,594 | 90,445 | 94,594 | 90,445 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 849,130 | 849,130 | 8,330,260 | 12,894 | 8,745 | 12,894 | 8,745 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 847,861 | 847,861 | 8,321,722 | 12,659 | 8,510 | 12,659 | 8,510 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 944,453 | 18,518.69 | 8,530,906 | 107,661 | 103,512 | 2,111 | 2,029.65 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 954,329 | 9,543.29 | 8,550,658 | 117,537 | 113,388 | 1,175.37 | 1,133.88 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 944,446 | 18,518.55 | 8,530,892 | 107,654 | 103,505 | 2,110.86 | 2,029.51 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 954,322 | 9,543.22 | 8,550,644 | 117,530 | 113,381 | 1,175.30 | 1,133.81 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 946,010 | 18,549.22 | 8,536,020 | 107,683 | 103,534 | 2,111.43 | 2,030.08 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 955,425 | 9,554.25 | 8,554,850 | 117,559 | 113,410 | 1,175.59 | 1,134.10 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 928,610 | 928,610 | 8,485,220 | 93,480 | 89,331 | 93,480 | 89,331 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,679 | 29,302.47 | 8,503,358 | 102,549 | 98,400 | 3,204.66 | 3,075 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 950,105 | 9,501.05 | 8,518,210 | 115,949 | 111,800 | 1,159.49 | 1,118 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 936,319 | 29,259.97 | 8,490,638 | 102,163 | 98,014 | 3,192.59 | 3,062.94 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 956,577 | 29,893.03 | 8,551,154 | 99,544 | 95,416 | 3,110.75 | 2,981.75 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 930,572 | 930,572 | 8,499,144 | 94,377 | 90,228 | 94,377 | 90,228 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 931,004 | 931,004 | 8,500,008 | 94,203 | 90,054 | 94,203 | 90,054 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 951,624 | 9,516.24 | 8,531,248 | 115,524 | 111,375 | 1,155.24 | 1,113.75 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 937,114 | 29,284.81 | 8,510,228 | 101,908 | 97,759 | 3,184.62 | 3,054.97 |
| append-log | retained | 100 | len | 1 / call | 1 | 847,775 | 847,775 | 8,311,550 | 12,668 | 8,519 | 12,668 | 8,519 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 848,842 | 848,842 | 8,333,684 | 12,666 | 8,517 | 12,666 | 8,517 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 1,671,157 | 16,711.57 | 11,574,314 | 757,931 | 672,799 | 7,579.31 | 6,727.99 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 1,062,294 | 10,622.94 | 8,758,588 | 225,072 | 139,536 | 2,250.72 | 1,395.36 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 1,028,111 | 32,128.47 | 8,690,222 | 190,889 | 105,353 | 5,965.28 | 3,292.28 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 932,118 | 932,118 | 8,498,236 | 94,896 | 9,360 | 94,896 | 9,360 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 1,015,971 | 1,015,971 | 8,665,942 | 178,749 | 93,213 | 178,749 | 93,213 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 847,384 | 847,384 | 8,322,768 | 12,254 | 8,105 | 12,254 | 8,105 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 955,656 | 29,864.25 | 8,539,312 | 99,177 | 95,049 | 3,099.28 | 2,970.28 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 936,832 | 117,104 | 8,501,664 | 95,852 | 91,703 | 11,981.50 | 11,462.88 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 1,355,767 | 42,367.72 | 9,847,534 | 497,047 | 411,180 | 15,532.72 | 12,849.38 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 1,176,449 | 1,176,449 | 8,990,898 | 339,580 | 253,834 | 339,580 | 253,834 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 849,471 | 849,471 | 8,336,942 | 13,161 | 8,802 | 13,161 | 8,802 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,027,606 | 32,112.69 | 9,185,212 | 168,556 | 164,218 | 5,267.38 | 5,131.81 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 931,823 | 931,823 | 8,495,646 | 95,011 | 90,652 | 95,011 | 90,652 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 849,740 | 849,740 | 8,331,480 | 13,389 | 9,030 | 13,389 | 9,030 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 848,471 | 848,471 | 8,322,942 | 13,154 | 8,795 | 13,154 | 8,795 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 944,535 | 18,520.29 | 8,531,070 | 107,628 | 103,269 | 2,110.35 | 2,024.88 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 954,235 | 9,542.35 | 8,550,470 | 117,328 | 112,969 | 1,173.28 | 1,129.69 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 944,528 | 18,520.16 | 8,531,056 | 107,621 | 103,262 | 2,110.22 | 2,024.75 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 954,228 | 9,542.28 | 8,550,456 | 117,321 | 112,962 | 1,173.21 | 1,129.62 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 946,092 | 18,550.82 | 8,536,184 | 107,650 | 103,291 | 2,110.78 | 2,025.31 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 955,331 | 9,553.31 | 8,554,662 | 117,350 | 112,991 | 1,173.50 | 1,129.91 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 929,138 | 929,138 | 8,486,276 | 94,008 | 89,528 | 94,008 | 89,528 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,855 | 29,307.97 | 8,503,710 | 102,725 | 98,245 | 3,210.16 | 3,070.16 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 950,017 | 9,500.17 | 8,518,034 | 115,861 | 111,381 | 1,158.61 | 1,113.81 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 936,583 | 29,268.22 | 8,491,166 | 102,427 | 97,947 | 3,200.84 | 3,060.84 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 958,307 | 29,947.09 | 8,554,614 | 101,274 | 96,815 | 3,164.81 | 3,025.47 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 931,006 | 931,006 | 8,500,012 | 94,696 | 90,337 | 94,696 | 90,337 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 931,222 | 931,222 | 8,500,444 | 94,542 | 90,062 | 94,542 | 90,062 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 951,530 | 9,515.30 | 8,531,060 | 115,315 | 110,956 | 1,153.15 | 1,109.56 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 937,290 | 29,290.31 | 8,510,580 | 102,084 | 97,604 | 3,190.12 | 3,050.12 |
| append-log | stable | 100 | len | 1 / call | 1 | 848,385 | 848,385 | 8,312,770 | 13,163 | 8,804 | 13,163 | 8,804 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 849,452 | 849,452 | 8,334,904 | 13,161 | 8,802 | 13,161 | 8,802 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 1,767,267 | 17,672.67 | 11,766,534 | 854,041 | 768,551 | 8,540.41 | 7,685.51 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 1,216,452 | 12,164.52 | 9,066,904 | 379,115 | 293,369 | 3,791.15 | 2,933.69 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 1,187,000 | 37,093.75 | 9,008,000 | 349,663 | 263,917 | 10,926.97 | 8,247.41 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 932,915 | 932,915 | 8,499,830 | 95,578 | 9,832 | 95,578 | 9,832 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 1,176,543 | 1,176,543 | 8,987,086 | 339,206 | 253,460 | 339,206 | 253,460 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 848,000 | 848,000 | 8,324,000 | 12,870 | 8,390 | 12,870 | 8,390 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 957,386 | 29,918.31 | 8,542,772 | 100,907 | 96,448 | 3,153.34 | 3,014 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 937,603 | 117,200.38 | 8,503,206 | 96,453 | 92,115 | 12,056.62 | 11,514.38 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 1,017,507 | 1,017,507 | 8,659,014 | 185,088 | 99,863 | 185,088 | 99,863 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 2,716,007 | 169.75 | 44,058,014 | 395,660 | 310,435 | 24.73 | 19.40 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 924,239 | 924,239 | 8,470,478 | 92,733 | 7,914 | 92,733 | 7,914 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 846,985 | 846,985 | 8,329,970 | 12,246 | 8,193 | 12,246 | 8,193 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 944,170 | 9,441.70 | 8,526,340 | 119,172 | 114,850 | 1,191.72 | 1,148.50 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 932,266 | 9,322.66 | 8,502,532 | 107,268 | 102,946 | 1,072.68 | 1,029.46 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 927,897 | 14,498.39 | 8,493,794 | 102,899 | 98,702 | 1,607.80 | 1,542.22 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 838,442 | 838,442 | 8,324,884 | 13,679 | 9,626 | 13,679 | 9,626 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 928,256 | 18,565.12 | 8,504,512 | 103,493 | 99,296 | 2,069.86 | 1,985.92 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 837,346 | 837,346 | 8,320,692 | 12,608 | 8,555 | 12,608 | 8,555 |
| blob | retained | 100 | finish | 1 / call | 1 | 1,006,171 | 1,006,171 | 8,634,342 | 174,665 | 89,846 | 174,665 | 89,846 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 916,525 | 916,525 | 8,455,050 | 92,697 | 7,878 | 92,697 | 7,878 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 837,227 | 837,227 | 8,300,454 | 12,512 | 8,459 | 12,512 | 8,459 |
| blob | retained | 100 | len | 1 / call | 1 | 837,140 | 837,140 | 8,290,280 | 12,520 | 8,467 | 12,520 | 8,467 |
| blob | retained | 100 | populate | 100 / byte | 1 | 1,240,320 | 12,403.20 | 9,326,640 | 391,530 | 306,230 | 3,915.30 | 3,062.30 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 926,199 | 57,887.44 | 8,482,398 | 102,295 | 98,098 | 6,393.44 | 6,131.12 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 836,731 | 836,731 | 8,303,462 | 12,827 | 8,774 | 12,827 | 8,774 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 926,754 | 14,480.53 | 8,483,508 | 102,850 | 98,653 | 1,607.03 | 1,541.45 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 927,203 | 9,272.03 | 8,484,406 | 103,299 | 99,102 | 1,032.99 | 991.02 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 926,577 | 18,531.54 | 8,483,154 | 102,673 | 98,476 | 2,053.46 | 1,969.52 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 838,114 | 838,114 | 8,320,228 | 13,506 | 9,453 | 13,506 | 9,453 |
| blob | retained | 100 | stats | 1 / call | 1 | 839,375 | 839,375 | 8,298,750 | 12,445 | 8,392 | 12,445 | 8,392 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 1,175,148 | 1,175,148 | 8,974,296 | 342,729 | 257,174 | 342,729 | 257,174 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 2,872,319 | 179.52 | 44,370,638 | 551,972 | 466,417 | 34.50 | 29.15 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 925,112 | 925,112 | 8,472,224 | 93,606 | 8,436 | 93,606 | 8,436 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 847,840 | 847,840 | 8,331,680 | 12,845 | 8,568 | 12,845 | 8,568 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 942,001 | 9,420.01 | 8,522,002 | 117,003 | 112,209 | 1,170.03 | 1,122.09 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 930,097 | 9,300.97 | 8,498,194 | 105,099 | 100,305 | 1,050.99 | 1,003.05 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 926,094 | 14,470.22 | 8,490,188 | 101,096 | 96,302 | 1,579.62 | 1,504.72 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 839,347 | 839,347 | 8,326,694 | 14,584 | 10,186 | 14,584 | 10,186 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 926,346 | 18,526.92 | 8,500,692 | 101,583 | 96,789 | 2,031.66 | 1,935.78 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 838,265 | 838,265 | 8,322,530 | 13,271 | 8,994 | 13,271 | 8,994 |
| blob | stable | 100 | finish | 1 / call | 1 | 1,007,010 | 1,007,010 | 8,636,020 | 175,504 | 90,334 | 175,504 | 90,334 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 917,398 | 917,398 | 8,456,796 | 93,570 | 8,400 | 93,570 | 8,400 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 838,146 | 838,146 | 8,302,292 | 13,175 | 8,898 | 13,175 | 8,898 |
| blob | stable | 100 | len | 1 / call | 1 | 838,059 | 838,059 | 8,292,118 | 13,183 | 8,906 | 13,183 | 8,906 |
| blob | stable | 100 | populate | 100 / byte | 1 | 1,225,309 | 12,253.09 | 9,296,618 | 376,519 | 290,862 | 3,765.19 | 2,908.62 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 924,536 | 57,783.50 | 8,479,072 | 100,632 | 95,749 | 6,289.50 | 5,984.31 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 837,717 | 837,717 | 8,305,434 | 13,813 | 9,415 | 13,813 | 9,415 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 924,984 | 14,452.88 | 8,479,968 | 101,080 | 96,182 | 1,579.38 | 1,502.84 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 925,440 | 9,254.40 | 8,480,880 | 101,536 | 96,638 | 1,015.36 | 966.38 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 924,914 | 18,498.28 | 8,479,828 | 101,010 | 96,127 | 2,020.20 | 1,922.54 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 839,128 | 839,128 | 8,322,256 | 14,371 | 10,094 | 14,371 | 10,094 |
| blob | stable | 100 | stats | 1 / call | 1 | 840,294 | 840,294 | 8,300,588 | 13,108 | 8,831 | 13,108 | 8,831 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 847,636 | 847,636 | 8,321,272 | 12,554 | 8,426 | 12,554 | 8,426 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 1,009,478 | 1,009,478 | 8,638,956 | 175,302 | 90,140 | 175,302 | 90,140 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 1,042,435 | 32,576.09 | 9,224,870 | 183,566 | 179,294 | 5,736.44 | 5,602.94 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 935,156 | 935,156 | 8,512,312 | 98,484 | 94,212 | 98,484 | 94,212 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 1,029,895 | 32,184.22 | 9,199,790 | 171,026 | 166,754 | 5,344.56 | 5,211.06 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 13,412,162 | 3,274.45 | 98,990,324 | 9,473,709 | 9,469,186 | 2,312.92 | 2,311.81 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 934,772 | 934,772 | 8,511,544 | 98,100 | 93,828 | 98,100 | 93,828 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 1,016,005 | 31,750.16 | 9,168,010 | 177,364 | 91,796 | 5,542.62 | 2,868.62 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 1,182,661 | 36,958.16 | 9,501,322 | 344,020 | 258,452 | 10,750.62 | 8,076.62 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 850,892 | 850,892 | 8,319,784 | 12,703 | 8,575 | 12,703 | 8,575 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 1,006,328 | 1,006,328 | 8,650,656 | 182,748 | 97,180 | 182,748 | 97,180 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 936,662 | 936,662 | 8,511,324 | 100,028 | 14,460 | 100,028 | 14,460 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 1,019,370 | 1,019,370 | 8,676,740 | 182,736 | 97,168 | 182,736 | 97,168 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 835,539 | 835,539 | 8,297,078 | 12,549 | 8,421 | 12,549 | 8,421 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 847,631 | 847,631 | 8,321,262 | 12,549 | 8,421 | 12,549 | 8,421 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 1,099,290 | 1,099,290 | 8,826,580 | 263,310 | 176,656 | 263,310 | 176,656 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 1,662,460 | 16,624.60 | 11,556,920 | 748,559 | 663,176 | 7,485.59 | 6,631.76 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 1,099,425 | 1,099,425 | 8,830,850 | 263,407 | 176,753 | 263,407 | 176,753 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 848,571 | 848,571 | 8,323,142 | 13,233 | 8,881 | 13,233 | 8,881 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 1,010,397 | 1,010,397 | 8,640,794 | 176,221 | 90,708 | 176,221 | 90,708 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 1,034,808 | 32,337.75 | 9,209,616 | 175,697 | 170,959 | 5,490.53 | 5,342.47 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 933,712 | 933,712 | 8,509,424 | 96,784 | 92,036 | 96,784 | 92,036 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 1,022,268 | 31,945.88 | 9,184,536 | 163,157 | 158,419 | 5,098.66 | 4,950.59 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 12,725,419 | 3,106.79 | 97,616,838 | 8,786,966 | 8,782,097 | 2,145.26 | 2,144.07 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 933,328 | 933,328 | 8,508,656 | 96,400 | 91,652 | 96,400 | 91,652 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 1,088,925 | 34,028.91 | 9,313,850 | 250,027 | 164,269 | 7,813.34 | 5,133.41 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 1,324,701 | 41,396.91 | 9,785,402 | 485,803 | 400,045 | 15,181.34 | 12,501.41 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 851,611 | 851,611 | 8,321,222 | 13,288 | 8,936 | 13,288 | 8,936 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 1,164,209 | 1,164,209 | 8,966,418 | 340,372 | 254,614 | 340,372 | 254,614 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 1,014,883 | 1,014,883 | 8,667,766 | 177,992 | 92,234 | 177,992 | 92,234 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 1,177,251 | 1,177,251 | 8,992,502 | 340,360 | 254,602 | 340,360 | 254,602 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 836,474 | 836,474 | 8,298,948 | 13,228 | 8,876 | 13,228 | 8,876 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 848,566 | 848,566 | 8,323,132 | 13,228 | 8,876 | 13,228 | 8,876 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 1,244,343 | 1,244,343 | 9,116,686 | 408,127 | 321,321 | 408,127 | 321,321 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 1,761,238 | 17,612.38 | 11,754,476 | 847,337 | 761,586 | 8,473.37 | 7,615.86 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 1,244,478 | 1,244,478 | 9,120,956 | 408,224 | 321,418 | 408,224 | 321,418 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 1,019,521 | 10,195.21 | 8,659,042 | 186,826 | 101,198 | 1,868.26 | 1,011.98 |
| cell | retained | 100 | get | 100 / byte | 1 | 931,183 | 9,311.83 | 8,478,366 | 99,412 | 95,137 | 994.12 | 951.37 |
| cell | retained | 100 | populate | 1 / set | 1 | 1,040,135 | 1,040,135 | 8,728,270 | 193,914 | 108,624 | 193,914 | 108,624 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 1,037,136 | 1,037,136 | 9,028,272 | 188,424 | 102,796 | 188,424 | 102,796 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 1,031,444 | 1,031,444 | 8,886,888 | 187,452 | 101,824 | 187,452 | 101,824 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 1,013,904 | 1,013,904 | 8,643,808 | 182,982 | 97,760 | 182,982 | 97,760 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 1,032,313 | 1,032,313 | 9,010,626 | 184,519 | 98,891 | 184,519 | 98,891 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 1,026,133 | 1,026,133 | 8,868,266 | 183,333 | 97,705 | 183,333 | 97,705 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 1,021,428 | 1,021,428 | 8,758,856 | 184,090 | 98,462 | 184,090 | 98,462 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 1,179,087 | 11,790.87 | 8,978,174 | 346,251 | 260,193 | 3,462.51 | 2,601.93 |
| cell | stable | 100 | get | 100 / byte | 1 | 930,551 | 9,305.51 | 8,477,102 | 98,645 | 93,894 | 986.45 | 938.94 |
| cell | stable | 100 | populate | 1 / set | 1 | 1,194,834 | 1,194,834 | 9,037,668 | 348,613 | 262,745 | 348,613 | 262,745 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 1,196,906 | 1,196,906 | 9,347,812 | 348,046 | 261,988 | 348,046 | 261,988 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 1,190,808 | 1,190,808 | 9,205,616 | 346,781 | 260,723 | 346,781 | 260,723 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 1,175,303 | 1,175,303 | 8,966,606 | 344,381 | 258,808 | 344,381 | 258,808 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 1,190,016 | 1,190,016 | 9,326,032 | 342,222 | 256,149 | 342,222 | 256,149 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 1,184,071 | 1,184,071 | 9,184,142 | 341,271 | 255,198 | 341,271 | 255,198 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 1,179,258 | 1,179,258 | 9,074,516 | 341,920 | 255,847 | 341,920 | 255,847 |
| deque | retained | 100 | back | 1 / entry | 1 | 929,191 | 929,191 | 8,476,382 | 94,065 | 89,916 | 94,065 | 89,916 |
| deque | retained | 100 | front | 1 / entry | 1 | 929,184 | 929,184 | 8,478,368 | 94,039 | 89,890 | 94,039 | 89,890 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,028,132 | 32,129.12 | 9,186,264 | 169,082 | 165,075 | 5,283.81 | 5,158.59 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 931,271 | 931,271 | 8,494,542 | 94,574 | 90,425 | 94,574 | 90,425 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 849,093 | 849,093 | 8,330,186 | 12,857 | 8,708 | 12,857 | 8,708 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 847,836 | 847,836 | 8,321,672 | 12,634 | 8,485 | 12,634 | 8,485 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 944,500 | 18,519.61 | 8,531,000 | 107,708 | 103,559 | 2,111.92 | 2,030.57 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 954,376 | 9,543.76 | 8,550,752 | 117,584 | 113,435 | 1,175.84 | 1,134.35 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 944,493 | 18,519.47 | 8,530,986 | 107,701 | 103,552 | 2,111.78 | 2,030.43 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 954,369 | 9,543.69 | 8,550,738 | 117,577 | 113,428 | 1,175.77 | 1,134.28 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 946,057 | 18,550.14 | 8,536,114 | 107,730 | 103,581 | 2,112.35 | 2,031 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 955,472 | 9,554.72 | 8,554,944 | 117,606 | 113,457 | 1,176.06 | 1,134.57 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 928,659 | 928,659 | 8,485,318 | 93,529 | 89,380 | 93,529 | 89,380 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,730 | 29,304.06 | 8,503,460 | 102,600 | 98,451 | 3,206.25 | 3,076.59 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 950,188 | 9,501.88 | 8,518,376 | 116,032 | 111,883 | 1,160.32 | 1,118.83 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 936,402 | 29,262.56 | 8,490,804 | 102,246 | 98,097 | 3,195.19 | 3,065.53 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 956,612 | 29,894.12 | 8,551,224 | 99,579 | 95,451 | 3,111.84 | 2,982.84 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 930,602 | 930,602 | 8,499,204 | 94,407 | 90,258 | 94,407 | 90,258 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 931,034 | 931,034 | 8,500,068 | 94,233 | 90,084 | 94,233 | 90,084 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 951,673 | 9,516.73 | 8,531,346 | 115,573 | 111,424 | 1,155.73 | 1,114.24 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 937,145 | 29,285.78 | 8,510,290 | 101,939 | 97,790 | 3,185.59 | 3,055.94 |
| deque | retained | 100 | len | 1 / call | 1 | 847,748 | 847,748 | 8,311,496 | 12,641 | 8,492 | 12,641 | 8,492 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 1,189,478 | 37,171.19 | 9,004,956 | 334,558 | 249,074 | 10,454.94 | 7,783.56 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 1,013,869 | 1,013,869 | 8,653,738 | 178,667 | 93,183 | 178,667 | 93,183 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 1,200,843 | 37,526.34 | 9,029,686 | 344,751 | 259,267 | 10,773.47 | 8,102.09 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 1,015,120 | 1,015,120 | 8,658,240 | 179,020 | 93,536 | 179,020 | 93,536 |
| deque | retained | 100 | populate | 100 / entry | 1 | 1,587,584 | 15,875.84 | 11,407,168 | 739,250 | 654,175 | 7,392.50 | 6,541.75 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 1,182,510 | 36,953.44 | 9,507,020 | 344,266 | 258,782 | 10,758.31 | 8,086.94 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 1,015,819 | 1,015,819 | 8,675,638 | 178,462 | 92,978 | 178,462 | 92,978 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 1,198,248 | 37,445.25 | 9,540,496 | 359,985 | 274,501 | 11,249.53 | 8,578.16 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 1,016,342 | 1,016,342 | 8,678,684 | 178,966 | 93,482 | 178,966 | 93,482 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 929,157 | 929,157 | 8,486,314 | 94,027 | 89,878 | 94,027 | 89,878 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 956,399 | 29,887.47 | 8,540,798 | 99,920 | 95,792 | 3,122.50 | 2,993.50 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 937,576 | 117,197 | 8,503,152 | 96,596 | 92,447 | 12,074.50 | 11,555.88 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 1,061,449 | 10,614.49 | 8,760,898 | 225,254 | 139,770 | 2,252.54 | 1,397.70 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 1,027,036 | 32,094.88 | 8,692,072 | 190,841 | 105,357 | 5,963.78 | 3,292.41 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 1,014,766 | 1,014,766 | 8,667,532 | 178,571 | 93,087 | 178,571 | 93,087 |
| deque | stable | 100 | back | 1 / entry | 1 | 929,811 | 929,811 | 8,477,622 | 94,570 | 90,211 | 94,570 | 90,211 |
| deque | stable | 100 | front | 1 / entry | 1 | 929,804 | 929,804 | 8,479,608 | 94,544 | 90,185 | 94,544 | 90,185 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,026,656 | 32,083 | 9,183,312 | 167,606 | 163,268 | 5,237.69 | 5,102.12 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 931,803 | 931,803 | 8,495,606 | 94,991 | 90,632 | 94,991 | 90,632 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 849,703 | 849,703 | 8,331,406 | 13,352 | 8,993 | 13,352 | 8,993 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 848,446 | 848,446 | 8,322,892 | 13,129 | 8,770 | 13,129 | 8,770 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 944,582 | 18,521.22 | 8,531,164 | 107,675 | 103,316 | 2,111.27 | 2,025.80 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 954,282 | 9,542.82 | 8,550,564 | 117,375 | 113,016 | 1,173.75 | 1,130.16 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 944,575 | 18,521.08 | 8,531,150 | 107,668 | 103,309 | 2,111.14 | 2,025.67 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 954,275 | 9,542.75 | 8,550,550 | 117,368 | 113,009 | 1,173.68 | 1,130.09 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 946,139 | 18,551.75 | 8,536,278 | 107,697 | 103,338 | 2,111.71 | 2,026.24 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 955,378 | 9,553.78 | 8,554,756 | 117,397 | 113,038 | 1,173.97 | 1,130.38 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 929,187 | 929,187 | 8,486,374 | 94,057 | 89,577 | 94,057 | 89,577 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,906 | 29,309.56 | 8,503,812 | 102,776 | 98,296 | 3,211.75 | 3,071.75 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 950,100 | 9,501 | 8,518,200 | 115,944 | 111,464 | 1,159.44 | 1,114.64 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 936,666 | 29,270.81 | 8,491,332 | 102,510 | 98,030 | 3,203.44 | 3,063.44 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 958,342 | 29,948.19 | 8,554,684 | 101,309 | 96,850 | 3,165.91 | 3,026.56 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 931,036 | 931,036 | 8,500,072 | 94,726 | 90,367 | 94,726 | 90,367 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 931,252 | 931,252 | 8,500,504 | 94,572 | 90,092 | 94,572 | 90,092 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 951,579 | 9,515.79 | 8,531,158 | 115,364 | 111,005 | 1,153.64 | 1,110.05 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 937,321 | 29,291.28 | 8,510,642 | 102,115 | 97,635 | 3,191.09 | 3,051.09 |
| deque | stable | 100 | len | 1 / call | 1 | 848,358 | 848,358 | 8,312,716 | 13,136 | 8,777 | 13,136 | 8,777 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 1,347,100 | 42,096.88 | 9,320,200 | 492,180 | 406,365 | 15,380.62 | 12,698.91 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 1,094,642 | 1,094,642 | 8,815,284 | 259,325 | 173,631 | 259,325 | 173,631 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 1,355,272 | 42,352.25 | 9,338,544 | 499,180 | 413,365 | 15,599.38 | 12,917.66 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 1,175,790 | 1,175,790 | 8,979,580 | 339,575 | 253,881 | 339,575 | 253,881 |
| deque | stable | 100 | populate | 100 / entry | 1 | 1,684,321 | 16,843.21 | 11,600,642 | 835,987 | 750,554 | 8,359.87 | 7,505.54 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 1,327,303 | 41,478.22 | 9,796,606 | 489,059 | 403,244 | 15,283.09 | 12,601.38 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 1,176,194 | 1,176,194 | 8,996,388 | 338,837 | 253,022 | 338,837 | 253,022 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 1,339,848 | 41,870.25 | 9,823,696 | 501,585 | 415,770 | 15,674.53 | 12,992.81 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 1,176,614 | 1,176,614 | 8,999,228 | 339,238 | 253,423 | 339,238 | 253,423 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 929,685 | 929,685 | 8,487,370 | 94,555 | 90,075 | 94,555 | 90,075 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 958,129 | 29,941.53 | 8,544,258 | 101,650 | 97,191 | 3,176.56 | 3,037.22 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 938,347 | 117,293.38 | 8,504,694 | 97,197 | 92,859 | 12,149.62 | 11,607.38 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 1,215,607 | 12,156.07 | 9,069,214 | 379,297 | 293,603 | 3,792.97 | 2,936.03 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 1,185,925 | 37,060.16 | 9,009,850 | 349,615 | 263,921 | 10,925.47 | 8,247.53 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 1,175,338 | 1,175,338 | 8,988,676 | 339,028 | 253,334 | 339,028 | 253,334 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 943,342 | 943,342 | 8,502,684 | 108,355 | 104,083 | 108,355 | 104,083 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 1,073,353 | 1,073,353 | 8,762,706 | 238,366 | 234,094 | 238,366 | 234,094 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 1,073,405 | 1,073,405 | 8,762,810 | 238,418 | 234,146 | 238,418 | 234,146 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 949,876 | 949,876 | 8,515,752 | 114,889 | 110,617 | 114,889 | 110,617 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 1,324,691 | 13,246.91 | 9,269,382 | 489,666 | 404,098 | 4,896.66 | 4,040.98 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,064,544 | 33,267 | 8,749,088 | 229,519 | 143,951 | 7,172.47 | 4,498.47 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 936,774 | 936,774 | 8,523,548 | 98,510 | 94,238 | 98,510 | 94,238 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 936,626 | 936,626 | 8,523,252 | 98,362 | 94,090 | 98,362 | 94,090 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 1,073,103 | 10,731.03 | 8,778,206 | 237,934 | 233,662 | 2,379.34 | 2,336.62 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,074,639 | 10,746.39 | 8,785,278 | 239,432 | 235,160 | 2,394.32 | 2,351.60 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 1,020,296 | 1,020,296 | 8,674,592 | 183,700 | 98,132 | 183,700 | 98,132 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 936,683 | 936,683 | 8,507,366 | 100,548 | 14,980 | 100,548 | 14,980 |
| hash-map | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,021,234 | 1,021,234 | 8,692,468 | 182,970 | 97,402 | 182,970 | 97,402 |
| hash-map | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,101,573 | 68,848.31 | 9,093,146 | 264,453 | 178,885 | 16,528.31 | 11,180.31 |
| hash-map | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,189,528 | 37,172.75 | 9,527,056 | 350,377 | 264,809 | 10,949.28 | 8,275.28 |
| hash-map | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,037,760 | 259,440 | 8,773,520 | 199,055 | 113,487 | 49,763.75 | 28,371.75 |
| hash-map | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,367,740 | 21,370.94 | 10,395,480 | 524,944 | 439,376 | 8,202.25 | 6,865.25 |
| hash-map | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,213,432 | 37,919.75 | 9,574,864 | 374,281 | 288,713 | 11,696.28 | 9,022.28 |
| hash-map | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 1,022,551 | 1,022,551 | 8,695,102 | 184,287 | 98,719 | 184,287 | 98,719 |
| hash-map | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 1,124,661 | 70,291.31 | 9,139,322 | 287,541 | 201,973 | 17,971.31 | 12,623.31 |
| hash-map | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 1,236,670 | 38,645.94 | 9,621,340 | 397,519 | 311,951 | 12,422.47 | 9,748.47 |
| hash-map | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 1,043,316 | 260,829 | 8,784,632 | 204,611 | 119,043 | 51,152.75 | 29,760.75 |
| hash-map | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 1,465,624 | 22,900.38 | 10,591,248 | 622,828 | 537,260 | 9,731.69 | 8,394.69 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,212,278 | 37,883.69 | 9,560,556 | 373,637 | 288,069 | 11,676.16 | 9,002.16 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 952,512 | 952,512 | 8,523,024 | 116,135 | 111,863 | 116,135 | 111,863 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 1,071,875 | 1,071,875 | 8,761,750 | 237,718 | 233,446 | 237,718 | 233,446 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 1,081,417 | 10,814.17 | 8,780,834 | 247,260 | 242,988 | 2,472.60 | 2,429.88 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 1,074,247 | 10,742.47 | 8,774,494 | 240,014 | 235,742 | 2,400.14 | 2,357.42 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 1,042,025 | 32,563.28 | 9,214,050 | 183,251 | 178,979 | 5,726.59 | 5,593.09 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 935,161 | 935,161 | 8,502,322 | 98,584 | 94,312 | 98,584 | 94,312 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 939,324 | 939,324 | 8,530,648 | 99,670 | 95,398 | 99,670 | 95,398 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 937,550 | 937,550 | 8,527,100 | 99,121 | 94,849 | 99,121 | 94,849 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 1,027,012 | 32,094.12 | 9,184,024 | 183,731 | 179,459 | 5,741.59 | 5,608.09 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 934,531 | 934,531 | 8,501,062 | 98,415 | 94,143 | 98,415 | 94,143 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 1,019,678 | 1,019,678 | 8,677,356 | 183,044 | 97,476 | 183,044 | 97,476 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,259,517 | 39,359.91 | 9,655,034 | 400,686 | 315,118 | 12,521.44 | 9,847.44 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 1,020,899 | 1,020,899 | 8,679,798 | 184,265 | 98,697 | 184,265 | 98,697 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,020,995 | 1,020,995 | 8,679,990 | 184,361 | 98,793 | 184,361 | 98,793 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 847,613 | 847,613 | 8,321,226 | 12,531 | 8,403 | 12,531 | 8,403 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 1,073,963 | 10,739.63 | 8,765,926 | 239,806 | 235,534 | 2,398.06 | 2,355.34 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,067,434 | 33,357.31 | 8,766,868 | 173,540 | 169,279 | 5,423.12 | 5,289.97 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 1,072,383 | 10,723.83 | 8,762,766 | 238,226 | 233,954 | 2,382.26 | 2,339.54 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 1,072,963 | 10,729.63 | 8,781,926 | 237,756 | 233,484 | 2,377.56 | 2,334.84 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 847,525 | 847,525 | 8,311,050 | 12,538 | 8,410 | 12,538 | 8,410 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 1,085,627 | 1,085,627 | 8,799,254 | 249,647 | 162,993 | 249,647 | 162,993 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,135,727 | 21,357.27 | 12,503,454 | 1,286,842 | 1,201,461 | 12,868.42 | 12,014.61 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 1,018,144 | 1,018,144 | 8,668,288 | 182,416 | 96,848 | 182,416 | 96,848 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 1,019,365 | 1,019,365 | 8,670,730 | 183,637 | 98,069 | 183,637 | 98,069 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,028,436 | 1,028,436 | 8,694,872 | 191,802 | 106,234 | 191,802 | 106,234 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 940,348 | 940,348 | 8,518,696 | 103,714 | 18,146 | 103,714 | 18,146 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 1,020,362 | 1,020,362 | 8,680,724 | 183,709 | 98,141 | 183,709 | 98,141 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 936,758 | 936,758 | 8,513,516 | 100,566 | 14,998 | 100,566 | 14,998 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 846,067 | 846,067 | 8,316,134 | 11,853 | 7,725 | 11,853 | 7,725 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 1,019,693 | 1,019,693 | 8,673,386 | 183,097 | 97,529 | 183,097 | 97,529 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 1,020,447 | 1,020,447 | 8,674,894 | 184,312 | 98,744 | 184,312 | 98,744 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 1,028,358 | 1,028,358 | 8,690,716 | 191,762 | 106,194 | 191,762 | 106,194 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 939,805 | 939,805 | 8,513,610 | 103,670 | 18,102 | 103,670 | 18,102 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,212,649 | 37,895.28 | 9,569,298 | 373,536 | 287,968 | 11,673 | 8,999 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,073,842 | 10,738.42 | 8,773,684 | 239,609 | 235,337 | 2,396.09 | 2,353.37 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 1,072,614 | 10,726.14 | 8,779,228 | 237,426 | 233,154 | 2,374.26 | 2,331.54 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 1,020,345 | 1,020,345 | 8,678,690 | 183,711 | 98,143 | 183,711 | 98,143 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 1,021,558 | 1,021,558 | 8,681,116 | 184,924 | 99,356 | 184,924 | 99,356 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 1,073,619 | 10,736.19 | 8,769,238 | 239,424 | 235,152 | 2,394.24 | 2,351.52 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,074,062 | 10,740.62 | 8,788,124 | 238,817 | 234,545 | 2,388.17 | 2,345.45 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 945,007 | 945,007 | 8,506,014 | 109,764 | 105,272 | 109,764 | 105,272 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 1,087,786 | 1,087,786 | 8,791,572 | 252,543 | 248,051 | 252,543 | 248,051 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 1,087,838 | 1,087,838 | 8,791,676 | 252,595 | 248,103 | 252,595 | 248,103 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 951,958 | 951,958 | 8,519,916 | 116,715 | 112,223 | 116,715 | 112,223 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 1,316,184 | 13,161.84 | 9,252,368 | 480,902 | 395,124 | 4,809.02 | 3,951.24 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,226,043 | 38,313.84 | 9,072,086 | 390,761 | 304,983 | 12,211.28 | 9,530.72 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 938,956 | 938,956 | 8,527,912 | 100,436 | 95,944 | 100,436 | 95,944 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 938,808 | 938,808 | 8,527,616 | 100,288 | 95,796 | 100,288 | 95,796 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 1,087,300 | 10,873 | 8,806,600 | 252,131 | 247,518 | 2,521.31 | 2,475.18 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,088,836 | 10,888.36 | 8,813,672 | 253,629 | 249,016 | 2,536.29 | 2,490.16 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 1,181,593 | 1,181,593 | 8,997,186 | 344,740 | 258,962 | 344,740 | 258,962 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 1,018,320 | 1,018,320 | 8,670,640 | 181,928 | 96,150 | 181,928 | 96,150 |
| hash-map | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,182,531 | 1,182,531 | 9,015,062 | 344,010 | 258,232 | 344,010 | 258,232 |
| hash-map | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,282,775 | 80,173.44 | 9,455,550 | 445,398 | 359,620 | 27,837.38 | 22,476.25 |
| hash-map | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,391,962 | 43,498.81 | 9,931,924 | 552,554 | 466,776 | 17,267.31 | 14,586.75 |
| hash-map | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,203,038 | 300,759.50 | 9,104,076 | 364,076 | 278,298 | 91,019 | 69,574.50 |
| hash-map | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,612,638 | 25,197.47 | 10,885,276 | 769,585 | 683,807 | 12,024.77 | 10,684.48 |
| hash-map | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,410,970 | 44,092.81 | 9,969,940 | 571,562 | 485,784 | 17,861.31 | 15,180.75 |
| hash-map | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 1,183,542 | 1,183,542 | 9,017,084 | 345,021 | 259,243 | 345,021 | 259,243 |
| hash-map | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 1,300,967 | 81,310.44 | 9,491,934 | 463,590 | 377,812 | 28,974.38 | 23,613.25 |
| hash-map | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 1,429,738 | 44,679.31 | 10,007,476 | 590,330 | 504,552 | 18,447.81 | 15,767.25 |
| hash-map | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 1,207,370 | 301,842.50 | 9,112,740 | 368,408 | 282,630 | 92,102 | 70,657.50 |
| hash-map | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 1,691,790 | 26,434.22 | 11,043,580 | 848,737 | 762,959 | 13,261.52 | 11,921.23 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,409,816 | 44,056.75 | 9,955,632 | 570,918 | 485,140 | 17,841.19 | 15,160.62 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 954,594 | 954,594 | 8,527,188 | 117,961 | 113,469 | 117,961 | 113,469 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 1,086,072 | 1,086,072 | 8,790,144 | 251,915 | 247,302 | 251,915 | 247,302 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 1,095,614 | 10,956.14 | 8,809,228 | 261,457 | 256,844 | 2,614.57 | 2,568.44 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 1,088,444 | 10,884.44 | 8,802,888 | 254,211 | 249,598 | 2,542.11 | 2,495.98 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 1,095,541 | 34,235.66 | 9,321,082 | 236,751 | 232,028 | 7,398.47 | 7,250.88 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 937,343 | 937,343 | 8,506,686 | 100,510 | 96,018 | 100,510 | 96,018 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 941,506 | 941,506 | 8,535,012 | 101,596 | 97,104 | 101,596 | 97,104 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 939,732 | 939,732 | 8,531,464 | 101,047 | 96,555 | 101,047 | 96,555 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 1,080,528 | 33,766.50 | 9,291,056 | 237,231 | 232,508 | 7,413.47 | 7,265.88 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 936,713 | 936,713 | 8,505,426 | 100,341 | 95,849 | 100,341 | 95,849 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,180,975 | 1,180,975 | 8,999,950 | 344,084 | 258,306 | 344,084 | 258,306 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,452,498 | 45,390.56 | 10,040,996 | 593,410 | 507,653 | 18,544.06 | 15,864.16 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 1,181,890 | 1,181,890 | 9,001,780 | 344,999 | 259,221 | 344,999 | 259,221 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,181,986 | 1,181,986 | 9,001,972 | 345,095 | 259,317 | 345,095 | 259,317 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 848,548 | 848,548 | 8,323,096 | 13,210 | 8,858 | 13,210 | 8,858 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 1,088,160 | 10,881.60 | 8,794,320 | 254,003 | 249,390 | 2,540.03 | 2,493.90 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,074,005 | 33,562.66 | 8,780,010 | 179,734 | 175,121 | 5,616.69 | 5,472.53 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 1,086,580 | 10,865.80 | 8,791,160 | 252,423 | 247,810 | 2,524.23 | 2,478.10 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 1,087,160 | 10,871.60 | 8,810,320 | 251,953 | 247,340 | 2,519.53 | 2,473.40 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 848,460 | 848,460 | 8,312,920 | 13,217 | 8,865 | 13,217 | 8,865 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 1,239,608 | 1,239,608 | 9,107,216 | 403,392 | 316,586 | 403,392 | 316,586 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,173,212 | 21,732.12 | 12,578,424 | 1,324,327 | 1,238,474 | 13,243.27 | 12,384.74 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 1,179,214 | 1,179,214 | 8,990,428 | 343,486 | 257,577 | 343,486 | 257,577 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 1,180,129 | 1,180,129 | 8,992,258 | 344,401 | 258,492 | 344,401 | 258,492 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,189,658 | 1,189,658 | 9,017,316 | 352,767 | 266,989 | 352,767 | 266,989 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 1,022,207 | 1,022,207 | 8,682,414 | 185,316 | 99,538 | 185,316 | 99,538 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 1,181,659 | 1,181,659 | 9,003,318 | 344,749 | 258,971 | 344,749 | 258,971 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 1,018,395 | 1,018,395 | 8,676,790 | 181,946 | 96,168 | 181,946 | 96,168 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 846,766 | 846,766 | 8,317,532 | 12,552 | 8,079 | 12,552 | 8,079 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 1,180,990 | 1,180,990 | 8,995,980 | 344,137 | 258,359 | 344,137 | 258,359 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 1,181,438 | 1,181,438 | 8,996,876 | 345,046 | 259,268 | 345,046 | 259,268 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 1,189,580 | 1,189,580 | 9,013,160 | 352,727 | 266,949 | 352,727 | 266,949 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 1,021,664 | 1,021,664 | 8,677,328 | 185,272 | 99,494 | 185,272 | 99,494 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,410,187 | 44,068.34 | 9,964,374 | 570,817 | 485,039 | 17,838.03 | 15,157.47 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,088,039 | 10,880.39 | 8,802,078 | 253,806 | 249,193 | 2,538.06 | 2,491.93 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 1,086,811 | 10,868.11 | 8,807,622 | 251,623 | 247,010 | 2,516.23 | 2,470.10 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 1,181,642 | 1,181,642 | 9,001,284 | 344,751 | 258,973 | 344,751 | 258,973 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 1,182,549 | 1,182,549 | 9,003,098 | 345,658 | 259,880 | 345,658 | 259,880 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 1,087,816 | 10,878.16 | 8,797,632 | 253,621 | 249,008 | 2,536.21 | 2,490.08 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,088,259 | 10,882.59 | 8,816,518 | 253,014 | 248,401 | 2,530.14 | 2,484.01 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 943,286 | 943,286 | 8,502,572 | 108,299 | 104,027 | 108,299 | 104,027 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 1,065,195 | 1,065,195 | 8,746,390 | 230,208 | 225,936 | 230,208 | 225,936 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 1,065,237 | 1,065,237 | 8,746,474 | 230,250 | 225,978 | 230,250 | 225,978 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 949,484 | 949,484 | 8,514,968 | 114,497 | 110,225 | 114,497 | 110,225 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 1,324,715 | 13,247.15 | 9,269,430 | 489,690 | 404,122 | 4,896.90 | 4,041.22 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,064,568 | 33,267.75 | 8,749,136 | 229,543 | 143,975 | 7,173.22 | 4,499.22 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 1,039,536 | 32,485.50 | 9,219,072 | 180,667 | 176,395 | 5,645.84 | 5,512.34 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 935,202 | 935,202 | 8,512,404 | 98,530 | 94,258 | 98,530 | 94,258 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 1,040,688 | 32,521.50 | 9,221,376 | 181,819 | 177,547 | 5,681.84 | 5,548.34 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 935,054 | 935,054 | 8,512,108 | 98,382 | 94,110 | 98,382 | 94,110 |
| hash-set | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 938,515 | 938,515 | 8,527,030 | 100,251 | 14,683 | 100,251 | 14,683 |
| hash-set | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 977,277 | 61,079.81 | 8,844,554 | 140,157 | 54,589 | 8,759.81 | 3,411.81 |
| hash-set | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,021,681 | 31,927.53 | 9,191,362 | 182,530 | 96,962 | 5,704.06 | 3,030.06 |
| hash-set | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 946,812 | 236,703 | 8,591,624 | 108,107 | 22,539 | 27,026.75 | 5,634.75 |
| hash-set | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,111,420 | 17,365.94 | 9,882,840 | 268,624 | 183,056 | 4,197.25 | 2,860.25 |
| hash-set | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,161,217 | 36,288.03 | 9,470,434 | 322,066 | 236,498 | 10,064.56 | 7,390.56 |
| hash-set | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 1,022,059 | 1,022,059 | 8,694,118 | 183,795 | 98,227 | 183,795 | 98,227 |
| hash-set | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 1,115,997 | 69,749.81 | 9,121,994 | 278,877 | 193,309 | 17,429.81 | 12,081.81 |
| hash-set | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 1,220,087 | 38,127.72 | 9,588,174 | 380,936 | 295,368 | 11,904.25 | 9,230.25 |
| hash-set | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 1,041,276 | 260,319 | 8,780,552 | 202,571 | 117,003 | 50,642.75 | 29,250.75 |
| hash-set | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 1,431,832 | 22,372.38 | 10,523,664 | 589,036 | 503,468 | 9,203.69 | 7,866.69 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,160,572 | 36,267.88 | 9,457,144 | 321,931 | 236,363 | 10,060.34 | 7,386.34 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 949,508 | 949,508 | 8,517,016 | 114,502 | 110,230 | 114,502 | 110,230 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 1,064,803 | 1,064,803 | 8,747,606 | 230,258 | 225,986 | 230,258 | 225,986 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 1,063,651 | 10,636.51 | 8,745,302 | 229,494 | 225,222 | 2,294.94 | 2,252.22 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 1,064,610 | 10,646.10 | 8,755,220 | 230,377 | 226,105 | 2,303.77 | 2,261.05 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 935,151 | 935,151 | 8,502,302 | 98,574 | 94,302 | 98,574 | 94,302 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 934,516 | 934,516 | 8,501,032 | 98,400 | 94,128 | 98,400 | 94,128 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 936,969 | 936,969 | 8,511,938 | 100,335 | 14,767 | 100,335 | 14,767 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,243,597 | 38,862.41 | 9,623,194 | 384,766 | 299,198 | 12,023.94 | 9,349.94 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 1,020,417 | 1,020,417 | 8,678,834 | 183,783 | 98,215 | 183,783 | 98,215 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,020,513 | 1,020,513 | 8,679,026 | 183,879 | 98,311 | 183,879 | 98,311 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 847,615 | 847,615 | 8,321,230 | 12,533 | 8,405 | 12,533 | 8,405 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 1,064,479 | 10,644.79 | 8,746,958 | 230,322 | 226,050 | 2,303.22 | 2,260.50 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,008,381 | 31,511.91 | 8,648,762 | 152,125 | 147,612 | 4,753.91 | 4,612.88 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 847,529 | 847,529 | 8,311,058 | 12,542 | 8,414 | 12,542 | 8,414 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 1,085,651 | 1,085,651 | 8,799,302 | 249,671 | 163,017 | 249,671 | 163,017 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,161,885 | 21,618.85 | 12,555,770 | 1,247,984 | 1,162,601 | 12,479.84 | 11,626.01 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,028,413 | 1,028,413 | 8,694,826 | 191,779 | 106,211 | 191,779 | 106,211 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 940,321 | 940,321 | 8,518,642 | 103,687 | 18,119 | 103,687 | 18,119 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 846,087 | 846,087 | 8,316,174 | 11,873 | 7,745 | 11,873 | 7,745 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 1,030,853 | 1,030,853 | 8,695,706 | 194,257 | 108,689 | 194,257 | 108,689 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 936,080 | 936,080 | 8,506,160 | 99,945 | 14,377 | 99,945 | 14,377 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,161,033 | 36,282.28 | 9,466,066 | 321,920 | 236,352 | 10,060 | 7,386 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 1,063,565 | 10,635.65 | 8,753,130 | 229,332 | 225,060 | 2,293.32 | 2,250.60 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 944,951 | 944,951 | 8,505,902 | 109,708 | 105,216 | 109,708 | 105,216 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 1,079,628 | 1,079,628 | 8,775,256 | 244,385 | 239,893 | 244,385 | 239,893 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 1,079,670 | 1,079,670 | 8,775,340 | 244,427 | 239,935 | 244,427 | 239,935 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 951,566 | 951,566 | 8,519,132 | 116,323 | 111,831 | 116,323 | 111,831 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 1,316,208 | 13,162.08 | 9,252,416 | 480,926 | 395,148 | 4,809.26 | 3,951.48 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,226,067 | 38,314.59 | 9,072,134 | 390,785 | 305,007 | 12,212.03 | 9,531.47 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 1,093,052 | 34,157.88 | 9,326,104 | 234,167 | 229,444 | 7,317.72 | 7,170.12 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 937,384 | 937,384 | 8,516,768 | 100,456 | 95,964 | 100,456 | 95,964 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 1,094,204 | 34,193.88 | 9,328,408 | 235,319 | 230,596 | 7,353.72 | 7,206.12 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 937,236 | 937,236 | 8,516,472 | 100,308 | 95,816 | 100,308 | 95,816 |
| hash-set | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,020,152 | 1,020,152 | 8,690,304 | 181,631 | 95,853 | 181,631 | 95,853 |
| hash-set | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,083,919 | 67,744.94 | 9,057,838 | 246,542 | 160,764 | 15,408.88 | 10,047.75 |
| hash-set | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,154,995 | 36,093.59 | 9,457,990 | 315,587 | 229,809 | 9,862.09 | 7,181.53 |
| hash-set | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,033,450 | 258,362.50 | 8,764,900 | 194,488 | 108,710 | 48,622 | 27,177.50 |
| hash-set | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,298,078 | 20,282.47 | 10,256,156 | 455,025 | 369,247 | 7,109.77 | 5,769.48 |
| hash-set | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,364,195 | 42,631.09 | 9,876,390 | 524,787 | 439,009 | 16,399.59 | 13,719.03 |
| hash-set | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 1,183,050 | 1,183,050 | 9,016,100 | 344,529 | 258,751 | 344,529 | 258,751 |
| hash-set | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 1,292,303 | 80,768.94 | 9,474,606 | 454,926 | 369,148 | 28,432.88 | 23,071.75 |
| hash-set | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 1,413,155 | 44,161.09 | 9,974,310 | 573,747 | 487,969 | 17,929.59 | 15,249.03 |
| hash-set | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 1,205,330 | 301,332.50 | 9,108,660 | 366,368 | 280,590 | 91,592 | 70,147.50 |
| hash-set | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 1,657,998 | 25,906.22 | 10,975,996 | 814,945 | 729,167 | 12,733.52 | 11,393.23 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,363,550 | 42,610.94 | 9,863,100 | 524,652 | 438,874 | 16,395.38 | 13,714.81 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 951,590 | 951,590 | 8,521,180 | 116,328 | 111,836 | 116,328 | 111,836 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 1,079,236 | 1,079,236 | 8,776,472 | 244,435 | 239,943 | 244,435 | 239,943 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 1,077,848 | 10,778.48 | 8,773,696 | 243,691 | 239,078 | 2,436.91 | 2,390.78 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 1,078,807 | 10,788.07 | 8,783,614 | 244,574 | 239,961 | 2,445.74 | 2,399.61 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 937,333 | 937,333 | 8,506,666 | 100,500 | 96,008 | 100,500 | 96,008 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 936,698 | 936,698 | 8,505,396 | 100,326 | 95,834 | 100,326 | 95,834 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,018,606 | 1,018,606 | 8,675,212 | 181,715 | 95,937 | 181,715 | 95,937 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,436,578 | 44,893.06 | 10,009,156 | 577,490 | 491,733 | 18,046.56 | 15,366.66 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 1,181,408 | 1,181,408 | 9,000,816 | 344,517 | 258,739 | 344,517 | 258,739 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,181,504 | 1,181,504 | 9,001,008 | 344,613 | 258,835 | 344,613 | 258,835 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 848,550 | 848,550 | 8,323,100 | 13,212 | 8,860 | 13,212 | 8,860 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 1,078,676 | 10,786.76 | 8,775,352 | 244,519 | 239,906 | 2,445.19 | 2,399.06 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,013,739 | 31,679.34 | 8,659,478 | 157,483 | 152,618 | 4,921.34 | 4,769.31 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 848,464 | 848,464 | 8,312,928 | 13,221 | 8,869 | 13,221 | 8,869 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 1,239,632 | 1,239,632 | 9,107,264 | 403,416 | 316,610 | 403,416 | 316,610 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,196,739 | 21,967.39 | 12,625,478 | 1,282,838 | 1,196,972 | 12,828.38 | 11,969.72 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,189,635 | 1,189,635 | 9,017,270 | 352,744 | 266,966 | 352,744 | 266,966 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 1,022,180 | 1,022,180 | 8,682,360 | 185,289 | 99,511 | 185,289 | 99,511 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 846,786 | 846,786 | 8,317,572 | 12,572 | 8,099 | 12,572 | 8,099 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 1,193,742 | 1,193,742 | 9,021,484 | 356,889 | 271,111 | 356,889 | 271,111 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 1,017,717 | 1,017,717 | 8,669,434 | 181,325 | 95,547 | 181,325 | 95,547 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,364,011 | 42,625.34 | 9,872,022 | 524,641 | 438,863 | 16,395.03 | 13,714.47 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 1,077,762 | 10,777.62 | 8,781,524 | 243,529 | 238,916 | 2,435.29 | 2,389.16 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 847,888 | 847,888 | 8,321,776 | 12,686 | 8,537 | 12,686 | 8,537 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,028,440 | 32,138.75 | 9,186,880 | 169,390 | 165,383 | 5,293.44 | 5,168.22 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 931,269 | 931,269 | 8,494,538 | 94,572 | 90,423 | 94,572 | 90,423 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 849,098 | 849,098 | 8,330,196 | 12,862 | 8,713 | 12,862 | 8,713 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 847,836 | 847,836 | 8,321,672 | 12,634 | 8,485 | 12,634 | 8,485 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 944,534 | 18,520.27 | 8,531,068 | 107,742 | 103,593 | 2,112.59 | 2,031.24 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 954,410 | 9,544.10 | 8,550,820 | 117,618 | 113,469 | 1,176.18 | 1,134.69 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 944,527 | 18,520.14 | 8,531,054 | 107,735 | 103,586 | 2,112.45 | 2,031.10 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 954,403 | 9,544.03 | 8,550,806 | 117,611 | 113,462 | 1,176.11 | 1,134.62 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 946,084 | 18,550.67 | 8,536,168 | 107,757 | 103,608 | 2,112.88 | 2,031.53 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 955,499 | 9,554.99 | 8,554,998 | 117,633 | 113,484 | 1,176.33 | 1,134.84 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 928,684 | 928,684 | 8,485,368 | 93,554 | 89,405 | 93,554 | 89,405 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,753 | 29,304.78 | 8,503,506 | 102,623 | 98,474 | 3,206.97 | 3,077.31 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 950,068 | 9,500.68 | 8,518,136 | 115,912 | 111,763 | 1,159.12 | 1,117.63 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 936,282 | 29,258.81 | 8,490,564 | 102,126 | 97,977 | 3,191.44 | 3,061.78 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 956,639 | 29,894.97 | 8,551,278 | 99,606 | 95,478 | 3,112.69 | 2,983.69 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 930,631 | 930,631 | 8,499,262 | 94,436 | 90,287 | 94,436 | 90,287 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 931,063 | 931,063 | 8,500,126 | 94,262 | 90,113 | 94,262 | 90,113 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 951,698 | 9,516.98 | 8,531,396 | 115,598 | 111,449 | 1,155.98 | 1,114.49 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 937,188 | 29,287.12 | 8,510,376 | 101,982 | 97,833 | 3,186.94 | 3,057.28 |
| history-ring | retained | 100 | len | 1 / call | 1 | 847,748 | 847,748 | 8,311,496 | 12,641 | 8,492 | 12,641 | 8,492 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 848,818 | 848,818 | 8,333,636 | 12,642 | 8,493 | 12,642 | 8,493 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 848,865 | 848,865 | 8,337,730 | 12,651 | 8,502 | 12,651 | 8,502 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 1,599,662 | 15,996.62 | 11,431,324 | 686,436 | 601,302 | 6,864.36 | 6,013.02 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 1,214,578 | 37,955.56 | 9,561,156 | 355,896 | 270,350 | 11,121.75 | 8,448.44 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 1,015,778 | 1,015,778 | 8,665,556 | 179,062 | 93,516 | 179,062 | 93,516 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 929,167 | 929,167 | 8,486,334 | 94,037 | 89,888 | 94,037 | 89,888 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 956,407 | 29,887.72 | 8,540,814 | 99,928 | 95,800 | 3,122.75 | 2,993.75 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 937,583 | 117,197.88 | 8,503,166 | 96,603 | 92,454 | 12,075.38 | 11,556.75 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 848,498 | 848,498 | 8,322,996 | 13,181 | 8,822 | 13,181 | 8,822 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,026,964 | 32,092.62 | 9,183,928 | 167,914 | 163,576 | 5,247.31 | 5,111.75 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 931,801 | 931,801 | 8,495,602 | 94,989 | 90,630 | 94,989 | 90,630 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 849,708 | 849,708 | 8,331,416 | 13,357 | 8,998 | 13,357 | 8,998 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 848,446 | 848,446 | 8,322,892 | 13,129 | 8,770 | 13,129 | 8,770 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 944,616 | 18,521.88 | 8,531,232 | 107,709 | 103,350 | 2,111.94 | 2,026.47 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 954,316 | 9,543.16 | 8,550,632 | 117,409 | 113,050 | 1,174.09 | 1,130.50 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 944,609 | 18,521.75 | 8,531,218 | 107,702 | 103,343 | 2,111.80 | 2,026.33 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 954,309 | 9,543.09 | 8,550,618 | 117,402 | 113,043 | 1,174.02 | 1,130.43 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 946,166 | 18,552.27 | 8,536,332 | 107,724 | 103,365 | 2,112.24 | 2,026.76 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 955,405 | 9,554.05 | 8,554,810 | 117,424 | 113,065 | 1,174.24 | 1,130.65 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 929,212 | 929,212 | 8,486,424 | 94,082 | 89,602 | 94,082 | 89,602 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,929 | 29,310.28 | 8,503,858 | 102,799 | 98,319 | 3,212.47 | 3,072.47 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 949,980 | 9,499.80 | 8,517,960 | 115,824 | 111,344 | 1,158.24 | 1,113.44 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 936,546 | 29,267.06 | 8,491,092 | 102,390 | 97,910 | 3,199.69 | 3,059.69 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 958,369 | 29,949.03 | 8,554,738 | 101,336 | 96,877 | 3,166.75 | 3,027.41 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 931,065 | 931,065 | 8,500,130 | 94,755 | 90,396 | 94,755 | 90,396 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 931,281 | 931,281 | 8,500,562 | 94,601 | 90,121 | 94,601 | 90,121 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 951,604 | 9,516.04 | 8,531,208 | 115,389 | 111,030 | 1,153.89 | 1,110.30 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 937,364 | 29,292.62 | 8,510,728 | 102,158 | 97,678 | 3,192.44 | 3,052.44 |
| history-ring | stable | 100 | len | 1 / call | 1 | 848,358 | 848,358 | 8,312,716 | 13,136 | 8,777 | 13,136 | 8,777 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 849,428 | 849,428 | 8,334,856 | 13,137 | 8,778 | 13,137 | 8,778 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 849,475 | 849,475 | 8,338,950 | 13,146 | 8,787 | 13,146 | 8,787 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 1,695,772 | 16,957.72 | 11,623,544 | 782,546 | 697,054 | 7,825.46 | 6,970.54 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 1,354,034 | 42,313.56 | 9,840,068 | 495,352 | 409,475 | 15,479.75 | 12,796.09 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 1,176,044 | 1,176,044 | 8,986,088 | 339,213 | 253,457 | 339,213 | 253,457 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 929,695 | 929,695 | 8,487,390 | 94,565 | 90,085 | 94,565 | 90,085 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 958,137 | 29,941.78 | 8,544,274 | 101,658 | 97,199 | 3,176.81 | 3,037.47 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 938,354 | 117,294.25 | 8,504,708 | 97,204 | 92,866 | 12,150.50 | 11,608.25 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 937,041 | 937,041 | 8,490,082 | 114,298 | 110,026 | 114,298 | 110,026 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 1,011,597 | 10,115.97 | 8,639,194 | 188,854 | 184,582 | 1,888.54 | 1,845.82 |
| map | retained | 100 | any_first | 1 / entries | 1 | 937,070 | 937,070 | 8,490,140 | 114,327 | 110,055 | 114,327 | 110,055 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 1,012,518 | 10,125.18 | 8,641,036 | 189,775 | 185,503 | 1,897.75 | 1,855.03 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,135,388 | 21,353.88 | 10,890,776 | 1,312,607 | 1,227,039 | 13,126.07 | 12,270.39 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 1,482,947 | 46,342.09 | 9,585,894 | 660,166 | 574,598 | 20,630.19 | 17,956.19 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 961,395 | 38,455.80 | 8,546,790 | 139,425 | 135,153 | 5,577 | 5,406.12 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 923,833 | 923,833 | 8,497,666 | 99,418 | 95,146 | 99,418 | 95,146 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 923,729 | 923,729 | 8,497,458 | 99,314 | 95,042 | 99,314 | 95,042 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,403,172 | 24,031.72 | 11,428,344 | 1,581,221 | 1,494,209 | 15,812.21 | 14,942.09 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,420,471 | 34,204.71 | 13,468,942 | 2,597,475 | 2,511,907 | 25,974.75 | 25,119.07 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 945,176 | 37,807.04 | 8,522,352 | 124,239 | 119,967 | 4,969.56 | 4,798.68 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 955,444 | 38,217.76 | 8,546,888 | 134,469 | 130,197 | 5,378.76 | 5,207.88 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 1,007,640 | 1,007,640 | 8,649,280 | 184,620 | 99,052 | 184,620 | 99,052 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 923,885 | 923,885 | 8,481,770 | 101,326 | 15,758 | 101,326 | 15,758 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,427,073 | 44,596.03 | 9,990,146 | 600,476 | 514,908 | 18,764.88 | 16,090.88 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,460,364 | 45,636.38 | 10,056,728 | 633,767 | 548,199 | 19,805.22 | 17,131.22 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,698,650 | 53,082.81 | 10,533,300 | 872,053 | 786,485 | 27,251.66 | 24,577.66 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,386,611 | 23,866.11 | 11,403,222 | 1,565,693 | 1,478,681 | 15,656.93 | 14,786.81 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,339,999 | 23,399.99 | 11,319,998 | 1,516,889 | 1,431,321 | 15,168.89 | 14,313.21 |
| map | retained | 100 | find_first | 1 / entries | 1 | 937,685 | 937,685 | 8,493,370 | 114,317 | 110,045 | 114,317 | 110,045 |
| map | retained | 100 | find_last | 100 / entries | 1 | 1,012,879 | 10,128.79 | 8,643,758 | 189,511 | 185,239 | 1,895.11 | 1,852.39 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 972,766 | 19,073.84 | 8,563,532 | 149,398 | 145,126 | 2,929.37 | 2,845.61 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 1,012,104 | 10,121.04 | 8,642,208 | 189,658 | 185,386 | 1,896.58 | 1,853.86 |
| map | retained | 100 | first | 1 / calls | 1 | 938,185 | 938,185 | 8,496,370 | 114,798 | 110,526 | 114,798 | 110,526 |
| map | retained | 100 | fold | 100 / entries | 1 | 1,019,681 | 10,196.81 | 8,657,362 | 197,768 | 193,496 | 1,977.68 | 1,934.96 |
| map | retained | 100 | for_each | 100 / entries | 1 | 1,011,917 | 10,119.17 | 8,649,834 | 189,928 | 185,656 | 1,899.28 | 1,856.56 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 3,296,199 | 32,961.99 | 13,220,398 | 2,475,300 | 2,388,236 | 24,753 | 23,882.36 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 1,072,538 | 33,516.81 | 9,275,076 | 224,396 | 220,124 | 7,012.38 | 6,878.88 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 922,883 | 922,883 | 8,477,766 | 99,882 | 95,610 | 99,882 | 95,610 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 924,777 | 924,777 | 8,501,554 | 99,737 | 95,465 | 99,737 | 95,465 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 923,360 | 923,360 | 8,498,720 | 99,242 | 94,970 | 99,242 | 94,970 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 921,919 | 921,919 | 8,475,838 | 99,379 | 95,107 | 99,379 | 95,107 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 1,013,990 | 1,013,990 | 8,665,980 | 190,932 | 105,364 | 190,932 | 105,364 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 1,015,836 | 1,015,836 | 8,669,672 | 192,778 | 107,210 | 192,778 | 107,210 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 835,435 | 835,435 | 8,296,870 | 12,597 | 8,469 | 12,597 | 8,469 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 955,535 | 38,221.40 | 8,539,070 | 134,636 | 130,364 | 5,385.44 | 5,214.56 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 1,013,599 | 10,135.99 | 8,645,198 | 191,686 | 187,414 | 1,916.86 | 1,874.14 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 956,321 | 29,885.03 | 8,530,642 | 134,408 | 130,136 | 4,200.25 | 4,066.75 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 960,756 | 30,023.62 | 8,557,512 | 139,781 | 135,509 | 4,368.16 | 4,234.66 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 1,023,002 | 10,230.02 | 8,672,004 | 201,013 | 196,741 | 2,010.13 | 1,967.41 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 966,016 | 30,188 | 8,558,032 | 144,027 | 139,755 | 4,500.84 | 4,367.34 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 980,842 | 9,808.42 | 8,579,684 | 158,929 | 154,657 | 1,589.29 | 1,546.57 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 944,434 | 29,513.56 | 8,506,868 | 122,521 | 118,249 | 3,828.78 | 3,695.28 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 954,130 | 38,165.20 | 8,562,260 | 130,526 | 126,254 | 5,221.04 | 5,050.16 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 948,888 | 37,955.52 | 8,543,776 | 125,360 | 121,088 | 5,014.40 | 4,843.52 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 988,378 | 9,883.78 | 8,602,756 | 166,389 | 162,117 | 1,663.89 | 1,621.17 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 952,330 | 29,760.31 | 8,530,660 | 130,341 | 126,069 | 4,073.16 | 3,939.66 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 946,243 | 37,849.72 | 8,528,486 | 125,268 | 120,996 | 5,010.72 | 4,839.84 |
| map | retained | 100 | last | 1 / calls | 1 | 940,311 | 940,311 | 8,498,622 | 116,943 | 112,671 | 116,943 | 112,671 |
| map | retained | 100 | len | 1 / calls | 1 | 835,338 | 835,338 | 8,286,676 | 12,595 | 8,467 | 12,595 | 8,467 |
| map | retained | 100 | new | 1 / calls | 1 | 1,069,742 | 1,069,742 | 8,771,484 | 248,805 | 162,151 | 248,805 | 162,151 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 1,042,538 | 1,042,538 | 8,713,076 | 220,184 | 134,616 | 220,184 | 134,616 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 1,036,522 | 1,036,522 | 8,699,044 | 213,078 | 127,510 | 213,078 | 127,510 |
| map | retained | 100 | populate | 100 / entry | 1 | 3,174,865 | 31,748.65 | 14,423,730 | 2,533,210 | 2,447,995 | 25,332.10 | 24,479.95 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 1,012,480 | 1,012,480 | 8,656,960 | 190,328 | 104,760 | 190,328 | 104,760 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 1,014,326 | 1,014,326 | 8,660,652 | 192,174 | 106,606 | 192,174 | 106,606 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 968,545 | 38,741.80 | 8,581,090 | 145,036 | 140,764 | 5,801.44 | 5,630.56 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 961,334 | 38,453.36 | 8,558,668 | 139,144 | 134,872 | 5,565.76 | 5,394.88 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 953,832 | 38,153.28 | 8,559,664 | 130,247 | 125,975 | 5,209.88 | 5,039 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 948,375 | 37,935 | 8,540,750 | 124,866 | 120,594 | 4,994.64 | 4,823.76 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 966,948 | 38,677.92 | 8,585,896 | 143,363 | 139,091 | 5,734.52 | 5,563.64 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 961,223 | 38,448.92 | 8,566,446 | 137,714 | 133,442 | 5,508.56 | 5,337.68 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 1,119,047 | 1,119,047 | 8,876,094 | 295,989 | 210,421 | 295,989 | 210,421 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 939,448 | 939,448 | 8,516,896 | 116,390 | 30,822 | 116,390 | 30,822 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 1,008,507 | 1,008,507 | 8,657,014 | 185,430 | 99,862 | 185,430 | 99,862 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 923,873 | 923,873 | 8,487,746 | 101,257 | 15,689 | 101,257 | 15,689 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,106,607 | 51,066.07 | 16,835,214 | 4,282,619 | 4,197,051 | 42,826.19 | 41,970.51 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 1,807,091 | 56,471.59 | 10,236,182 | 983,103 | 897,535 | 30,721.97 | 28,047.97 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 950,003 | 29,687.59 | 8,548,006 | 127,936 | 123,664 | 3,998 | 3,864.50 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 961,658 | 30,051.81 | 8,575,316 | 139,553 | 135,281 | 4,361.03 | 4,227.53 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 949,555 | 29,673.59 | 8,551,110 | 127,450 | 123,178 | 3,982.81 | 3,849.31 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 949,526 | 29,672.69 | 8,549,052 | 127,440 | 123,168 | 3,982.50 | 3,849 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 959,691 | 29,990.34 | 8,561,382 | 138,659 | 134,387 | 4,333.09 | 4,199.59 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 960,665 | 30,020.78 | 8,577,330 | 138,522 | 134,250 | 4,328.81 | 4,195.31 |
| map | retained | 100 | storage | 1 / calls | 1 | 833,887 | 833,887 | 8,291,774 | 11,917 | 7,789 | 11,917 | 7,789 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 1,014,388 | 1,014,388 | 8,662,776 | 191,368 | 105,800 | 191,368 | 105,800 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 1,015,388 | 1,015,388 | 8,664,776 | 192,829 | 107,261 | 192,829 | 107,261 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 1,121,628 | 1,121,628 | 8,889,256 | 296,645 | 211,077 | 296,645 | 211,077 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 940,425 | 940,425 | 8,526,850 | 116,364 | 30,796 | 116,364 | 30,796 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 1,119,420 | 1,119,420 | 8,872,840 | 296,400 | 210,832 | 296,400 | 210,832 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 938,948 | 938,948 | 8,511,896 | 116,389 | 30,821 | 116,389 | 30,821 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,699,595 | 53,112.34 | 10,543,190 | 872,007 | 786,439 | 27,250.22 | 24,576.22 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 1,111,823 | 11,118.23 | 8,849,646 | 289,834 | 285,562 | 2,898.34 | 2,855.62 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 988,041 | 30,876.28 | 8,602,082 | 166,052 | 161,780 | 5,189.12 | 5,055.62 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 944,716 | 37,788.64 | 8,523,432 | 123,760 | 119,488 | 4,950.40 | 4,779.52 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 956,128 | 38,245.12 | 8,538,256 | 134,139 | 129,867 | 5,365.56 | 5,194.68 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 1,008,524 | 1,008,524 | 8,655,048 | 185,466 | 99,898 | 185,466 | 99,898 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 1,019,430 | 1,019,430 | 8,676,860 | 196,372 | 110,804 | 196,372 | 110,804 |
| map | retained | 100 | values_full | 100 / entries | 1 | 1,012,703 | 10,127.03 | 8,647,406 | 190,752 | 186,480 | 1,907.52 | 1,864.80 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 955,765 | 29,867.66 | 8,533,530 | 133,814 | 129,542 | 4,181.69 | 4,048.19 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 955,009 | 38,200.36 | 8,550,018 | 133,996 | 129,724 | 5,359.84 | 5,188.96 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 944,323 | 944,323 | 8,504,646 | 121,324 | 116,821 | 121,324 | 116,821 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 1,021,639 | 10,216.39 | 8,659,278 | 198,640 | 194,137 | 1,986.40 | 1,941.37 |
| map | stable | 100 | any_first | 1 / entries | 1 | 944,352 | 944,352 | 8,504,704 | 121,353 | 116,850 | 121,353 | 116,850 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 1,022,560 | 10,225.60 | 8,661,120 | 199,561 | 195,058 | 1,995.61 | 1,950.58 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,305,108 | 23,051.08 | 11,230,216 | 1,482,070 | 1,396,309 | 14,820.70 | 13,963.09 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 1,664,553 | 52,017.28 | 9,949,106 | 841,515 | 755,754 | 26,297.34 | 23,617.31 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 968,298 | 38,731.92 | 8,560,596 | 146,328 | 141,704 | 5,853.12 | 5,668.16 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 851,203 | 851,203 | 8,352,406 | 26,532 | 22,029 | 26,532 | 22,029 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 851,099 | 851,099 | 8,352,198 | 26,428 | 21,925 | 26,428 | 21,925 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,367,585 | 23,675.85 | 11,357,170 | 1,545,634 | 1,458,263 | 15,456.34 | 14,582.63 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,684,996 | 36,849.96 | 13,997,992 | 2,862,121 | 2,776,219 | 28,621.21 | 27,762.19 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 953,088 | 38,123.52 | 8,538,176 | 132,151 | 127,527 | 5,286.04 | 5,101.08 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 962,445 | 38,497.80 | 8,560,890 | 141,470 | 136,846 | 5,658.80 | 5,473.84 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 1,174,737 | 1,174,737 | 8,983,474 | 351,460 | 265,699 | 351,460 | 265,699 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 931,224 | 931,224 | 8,496,448 | 108,408 | 22,647 | 108,408 | 22,647 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,708,593 | 53,393.53 | 10,553,186 | 881,739 | 795,978 | 27,554.34 | 24,874.31 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,742,655 | 54,457.97 | 10,621,310 | 915,801 | 830,040 | 28,618.78 | 25,938.75 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,974,289 | 61,696.53 | 11,084,578 | 1,147,435 | 1,061,674 | 35,857.34 | 33,177.31 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,462,680 | 24,626.80 | 11,555,360 | 1,641,762 | 1,554,391 | 16,417.62 | 15,543.91 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,405,592 | 24,055.92 | 11,451,184 | 1,582,603 | 1,496,701 | 15,826.03 | 14,967.01 |
| map | stable | 100 | find_first | 1 / entries | 1 | 944,967 | 944,967 | 8,507,934 | 121,343 | 116,840 | 121,343 | 116,840 |
| map | stable | 100 | find_last | 100 / entries | 1 | 1,022,921 | 10,229.21 | 8,663,842 | 199,297 | 194,794 | 1,992.97 | 1,947.94 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 981,428 | 19,243.69 | 8,580,856 | 157,804 | 153,301 | 3,094.20 | 3,005.90 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 1,022,146 | 10,221.46 | 8,662,292 | 199,444 | 194,941 | 1,994.44 | 1,949.41 |
| map | stable | 100 | first | 1 / calls | 1 | 945,467 | 945,467 | 8,510,934 | 121,824 | 117,321 | 121,824 | 117,321 |
| map | stable | 100 | fold | 100 / entries | 1 | 1,029,487 | 10,294.87 | 8,676,974 | 207,574 | 202,950 | 2,075.74 | 2,029.50 |
| map | stable | 100 | for_each | 100 / entries | 1 | 1,021,723 | 10,217.23 | 8,669,446 | 199,734 | 195,110 | 1,997.34 | 1,951.10 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 3,540,182 | 35,401.82 | 13,708,364 | 2,719,283 | 2,631,933 | 27,192.83 | 26,319.33 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 1,212,964 | 37,905.12 | 9,555,928 | 364,580 | 360,098 | 11,393.12 | 11,253.06 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 930,351 | 930,351 | 8,492,702 | 107,094 | 102,591 | 107,094 | 102,591 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 932,245 | 932,245 | 8,516,490 | 106,949 | 102,446 | 106,949 | 102,446 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 850,730 | 850,730 | 8,353,460 | 26,356 | 21,853 | 26,356 | 21,853 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 849,289 | 849,289 | 8,330,578 | 26,493 | 21,990 | 26,493 | 21,990 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 1,180,649 | 1,180,649 | 8,999,298 | 357,334 | 271,573 | 357,334 | 271,573 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 1,182,708 | 1,182,708 | 9,003,416 | 359,393 | 273,632 | 359,393 | 273,632 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 836,370 | 836,370 | 8,298,740 | 13,276 | 8,924 | 13,276 | 8,924 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 962,536 | 38,501.44 | 8,553,072 | 141,637 | 137,013 | 5,665.48 | 5,480.52 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 1,023,405 | 10,234.05 | 8,664,810 | 201,492 | 196,868 | 2,014.92 | 1,968.68 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 964,057 | 30,126.78 | 8,546,114 | 142,144 | 137,520 | 4,442 | 4,297.50 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 968,915 | 30,278.59 | 8,573,830 | 147,940 | 143,212 | 4,623.12 | 4,475.38 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 1,033,013 | 10,330.13 | 8,692,026 | 211,024 | 206,296 | 2,110.24 | 2,062.96 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 973,957 | 30,436.16 | 8,573,914 | 151,968 | 147,240 | 4,749 | 4,601.25 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 991,088 | 9,910.88 | 8,600,176 | 169,175 | 164,551 | 1,691.75 | 1,645.51 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 952,346 | 29,760.81 | 8,522,692 | 130,433 | 125,809 | 4,076.03 | 3,931.53 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 962,473 | 38,498.92 | 8,578,946 | 138,869 | 134,141 | 5,554.76 | 5,365.64 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 956,800 | 38,272 | 8,559,600 | 133,272 | 128,648 | 5,330.88 | 5,145.92 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 999,055 | 9,990.55 | 8,624,110 | 177,066 | 172,338 | 1,770.66 | 1,723.38 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 960,673 | 30,021.03 | 8,547,346 | 138,684 | 133,956 | 4,333.88 | 4,186.12 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 954,155 | 38,166.20 | 8,544,310 | 133,180 | 128,556 | 5,327.20 | 5,142.24 |
| map | stable | 100 | last | 1 / calls | 1 | 867,779 | 867,779 | 8,353,558 | 44,155 | 39,652 | 44,155 | 39,652 |
| map | stable | 100 | len | 1 / calls | 1 | 836,273 | 836,273 | 8,288,546 | 13,274 | 8,922 | 13,274 | 8,922 |
| map | stable | 100 | new | 1 / calls | 1 | 1,222,442 | 1,222,442 | 9,076,884 | 401,505 | 314,578 | 401,505 | 314,578 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 1,209,895 | 1,209,895 | 9,047,790 | 387,284 | 301,523 | 387,284 | 301,523 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 1,203,879 | 1,203,879 | 9,033,758 | 380,178 | 294,417 | 380,178 | 294,417 |
| map | stable | 100 | populate | 100 / entry | 1 | 3,362,923 | 33,629.23 | 14,799,846 | 2,721,268 | 2,635,587 | 27,212.68 | 26,355.87 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 1,178,882 | 1,178,882 | 8,989,764 | 356,730 | 270,827 | 356,730 | 270,827 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 1,180,941 | 1,180,941 | 8,993,882 | 358,789 | 272,886 | 358,789 | 272,886 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 979,338 | 39,173.52 | 8,602,676 | 155,829 | 151,101 | 6,233.16 | 6,044.04 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 971,696 | 38,867.84 | 8,579,392 | 149,506 | 144,882 | 5,980.24 | 5,795.28 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 962,175 | 38,487 | 8,576,350 | 138,590 | 133,862 | 5,543.60 | 5,354.48 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 956,287 | 38,251.48 | 8,556,574 | 132,778 | 128,154 | 5,311.12 | 5,126.16 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 977,741 | 39,109.64 | 8,607,482 | 154,156 | 149,428 | 6,166.24 | 5,977.12 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 971,585 | 38,863.40 | 8,587,170 | 148,076 | 143,452 | 5,923.04 | 5,738.08 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 1,290,278 | 1,290,278 | 9,218,556 | 466,963 | 381,202 | 466,963 | 381,202 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 947,275 | 947,275 | 8,532,550 | 123,960 | 38,199 | 123,960 | 38,199 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 1,175,298 | 1,175,298 | 8,990,596 | 351,964 | 266,203 | 351,964 | 266,203 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 931,212 | 931,212 | 8,502,424 | 108,339 | 22,578 | 108,339 | 22,578 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,627,732 | 56,277.32 | 17,877,464 | 4,803,865 | 4,717,962 | 48,038.65 | 47,179.62 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 2,046,024 | 63,938.25 | 10,714,048 | 1,222,157 | 1,136,254 | 38,192.41 | 35,507.94 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 958,338 | 29,948.06 | 8,564,676 | 136,271 | 131,543 | 4,258.47 | 4,110.72 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 969,817 | 30,306.78 | 8,591,634 | 147,712 | 142,984 | 4,616 | 4,468.25 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 957,890 | 29,934.06 | 8,567,780 | 135,785 | 131,057 | 4,243.28 | 4,095.53 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 957,861 | 29,933.16 | 8,565,722 | 135,775 | 131,047 | 4,242.97 | 4,095.22 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 967,850 | 30,245.31 | 8,577,700 | 146,818 | 142,090 | 4,588.06 | 4,440.31 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 968,824 | 30,275.75 | 8,593,648 | 146,681 | 141,953 | 4,583.78 | 4,436.03 |
| map | stable | 100 | storage | 1 / calls | 1 | 834,586 | 834,586 | 8,293,172 | 12,616 | 8,143 | 12,616 | 8,143 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 1,181,145 | 1,181,145 | 8,996,290 | 357,868 | 272,107 | 357,868 | 272,107 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 1,182,260 | 1,182,260 | 8,998,520 | 359,444 | 273,683 | 359,444 | 273,683 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 1,292,957 | 1,292,957 | 9,231,914 | 467,717 | 381,956 | 467,717 | 381,956 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 948,252 | 948,252 | 8,542,504 | 123,934 | 38,173 | 123,934 | 38,173 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 1,290,749 | 1,290,749 | 9,215,498 | 467,472 | 381,711 | 467,472 | 381,711 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 946,775 | 946,775 | 8,527,550 | 123,959 | 38,198 | 123,959 | 38,198 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,975,234 | 61,726.06 | 11,094,468 | 1,147,389 | 1,061,628 | 35,855.91 | 33,175.88 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 1,121,629 | 11,216.29 | 8,869,258 | 299,640 | 295,016 | 2,996.40 | 2,950.16 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 995,777 | 31,118.03 | 8,617,554 | 173,788 | 169,164 | 5,430.88 | 5,286.38 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 952,628 | 38,105.12 | 8,539,256 | 131,672 | 127,048 | 5,266.88 | 5,081.92 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 963,129 | 38,525.16 | 8,552,258 | 141,140 | 136,516 | 5,645.60 | 5,460.64 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 1,175,315 | 1,175,315 | 8,988,630 | 352,000 | 266,239 | 352,000 | 266,239 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 1,190,497 | 1,190,497 | 9,018,994 | 367,182 | 281,421 | 367,182 | 281,421 |
| map | stable | 100 | values_full | 100 / entries | 1 | 1,022,509 | 10,225.09 | 8,667,018 | 200,558 | 195,934 | 2,005.58 | 1,959.34 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 963,501 | 30,109.41 | 8,549,002 | 141,550 | 136,926 | 4,423.44 | 4,278.94 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 962,010 | 38,480.40 | 8,564,020 | 140,997 | 136,373 | 5,639.88 | 5,454.92 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 1,244,643 | 38,895.09 | 11,741,286 | 214,551 | 210,279 | 6,704.72 | 6,571.22 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 927,636 | 927,636 | 8,563,272 | 96,974 | 92,702 | 96,974 | 92,702 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 943,507 | 943,507 | 8,595,014 | 99,669 | 95,397 | 99,669 | 95,397 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,433,456 | 44,795.50 | 12,622,912 | 400,105 | 314,454 | 12,503.28 | 9,826.69 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 1,029,390 | 1,029,390 | 8,774,780 | 184,669 | 99,018 | 184,669 | 99,018 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 1,260,025 | 39,375.78 | 11,762,050 | 230,028 | 225,756 | 7,188.38 | 7,054.88 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 926,474 | 926,474 | 8,550,948 | 97,079 | 92,807 | 97,079 | 92,807 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 943,578 | 943,578 | 8,585,156 | 100,173 | 95,901 | 100,173 | 95,901 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 1,075,144 | 10,751.44 | 8,766,288 | 240,068 | 235,917 | 2,400.68 | 2,359.17 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 1,074,801 | 10,748.01 | 8,783,602 | 238,675 | 234,524 | 2,386.75 | 2,345.24 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,930,151 | 60,317.22 | 10,996,302 | 979,792 | 893,777 | 30,618.50 | 27,930.53 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 1,040,899 | 1,040,899 | 8,719,798 | 200,677 | 114,793 | 200,677 | 114,793 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 847,707 | 847,707 | 8,321,414 | 12,625 | 8,497 | 12,625 | 8,497 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 955,400 | 955,400 | 8,620,800 | 112,060 | 107,788 | 112,060 | 107,788 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 987,339 | 30,854.34 | 8,684,678 | 143,999 | 139,727 | 4,499.97 | 4,366.47 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 1,024,348 | 10,243.48 | 8,666,696 | 189,342 | 185,070 | 1,893.42 | 1,850.70 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 1,075,300 | 10,753 | 8,776,600 | 240,129 | 235,978 | 2,401.29 | 2,359.78 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 1,024,043 | 10,240.43 | 8,684,086 | 187,987 | 183,715 | 1,879.87 | 1,837.15 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 1,074,851 | 10,748.51 | 8,791,702 | 238,649 | 234,498 | 2,386.49 | 2,344.98 |
| node-store | retained | 100 | len | 1 / call | 1 | 847,621 | 847,621 | 8,311,242 | 12,634 | 8,506 | 12,634 | 8,506 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 3,968,928 | 39,689.28 | 16,169,856 | 2,834,442 | 2,748,801 | 28,344.42 | 27,488.01 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 3,633,456 | 113,545.50 | 16,514,912 | 2,603,402 | 2,517,751 | 81,356.31 | 78,679.72 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 954,732 | 954,732 | 8,613,464 | 124,819 | 39,168 | 124,819 | 39,168 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 1,179,918 | 1,179,918 | 9,063,836 | 336,456 | 250,805 | 336,456 | 250,805 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 953,342 | 953,342 | 8,606,684 | 110,767 | 106,495 | 110,767 | 106,495 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 1,194,049 | 1,194,049 | 9,088,098 | 253,195 | 248,927 | 253,195 | 248,927 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 1,205,644 | 1,205,644 | 9,111,288 | 250,029 | 245,652 | 250,029 | 245,652 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 1,055,011 | 10,550.11 | 8,740,022 | 218,553 | 214,281 | 2,185.53 | 2,142.81 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 1,096,437 | 10,964.37 | 8,822,874 | 259,979 | 255,707 | 2,599.79 | 2,557.07 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 1,186,322 | 1,186,322 | 8,990,644 | 239,133 | 234,756 | 239,133 | 234,756 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 843,917 | 843,917 | 8,305,834 | 9,760 | 5,632 | 9,760 | 5,632 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 1,382,151 | 43,192.22 | 12,016,302 | 351,923 | 347,441 | 10,997.59 | 10,857.53 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 857,582 | 857,582 | 8,423,164 | 26,664 | 22,161 | 26,664 | 22,161 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 870,810 | 870,810 | 8,449,620 | 26,716 | 22,213 | 26,716 | 22,213 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,726,793 | 53,962.28 | 13,209,586 | 693,306 | 607,462 | 21,665.81 | 18,983.19 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 1,196,633 | 1,196,633 | 9,109,266 | 351,655 | 265,811 | 351,655 | 265,811 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 1,400,669 | 43,770.91 | 12,043,338 | 370,536 | 366,054 | 11,579.25 | 11,439.19 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 856,420 | 856,420 | 8,410,840 | 26,769 | 22,266 | 26,769 | 22,266 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 870,979 | 870,979 | 8,439,958 | 27,318 | 22,815 | 27,318 | 22,815 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 1,085,810 | 10,858.10 | 8,787,620 | 250,688 | 246,064 | 2,506.88 | 2,460.64 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 1,085,467 | 10,854.67 | 8,804,934 | 249,295 | 244,671 | 2,492.95 | 2,446.71 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,205,832 | 68,932.25 | 11,547,664 | 1,255,271 | 1,168,959 | 39,227.22 | 36,529.97 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 1,207,414 | 1,207,414 | 9,052,828 | 367,050 | 280,696 | 367,050 | 280,696 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 848,626 | 848,626 | 8,323,252 | 13,288 | 8,936 | 13,288 | 8,936 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 882,703 | 882,703 | 8,475,406 | 39,107 | 34,604 | 39,107 | 34,604 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 994,740 | 31,085.62 | 8,699,480 | 151,144 | 146,641 | 4,723.25 | 4,582.53 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 1,033,830 | 10,338.30 | 8,685,660 | 198,568 | 194,065 | 1,985.68 | 1,940.65 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 1,085,966 | 10,859.66 | 8,797,932 | 250,749 | 246,125 | 2,507.49 | 2,461.25 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 1,033,525 | 10,335.25 | 8,703,050 | 197,213 | 192,710 | 1,972.13 | 1,927.10 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 1,085,517 | 10,855.17 | 8,813,034 | 249,269 | 244,645 | 2,492.69 | 2,446.45 |
| node-store | stable | 100 | len | 1 / call | 1 | 848,540 | 848,540 | 8,313,080 | 13,297 | 8,945 | 13,297 | 8,945 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 4,162,727 | 41,627.27 | 16,557,454 | 3,027,425 | 2,941,496 | 30,274.25 | 29,414.96 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,973,617 | 124,175.53 | 17,195,234 | 2,943,427 | 2,857,583 | 91,982.09 | 89,299.47 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 964,647 | 964,647 | 8,633,294 | 134,477 | 48,633 | 134,477 | 48,633 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 1,347,016 | 1,347,016 | 9,398,032 | 503,297 | 417,453 | 503,297 | 417,453 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 880,409 | 880,409 | 8,460,818 | 37,834 | 33,210 | 37,834 | 33,210 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 1,195,184 | 1,195,184 | 9,090,368 | 253,849 | 249,361 | 253,849 | 249,361 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 1,205,583 | 1,205,583 | 9,111,166 | 249,652 | 245,065 | 249,652 | 245,065 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 1,076,004 | 10,760.04 | 8,782,008 | 239,290 | 234,787 | 2,392.90 | 2,347.87 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 1,130,337 | 11,303.37 | 8,890,674 | 293,623 | 289,120 | 2,936.23 | 2,891.20 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 1,185,483 | 1,185,483 | 8,988,966 | 237,978 | 233,391 | 237,978 | 233,391 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 844,627 | 844,627 | 8,307,254 | 10,470 | 5,997 | 10,470 | 5,997 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 6,931,210 | 69,312.10 | 20,482,420 | 6,096,185 | 6,010,617 | 60,961.85 | 60,106.17 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 3,134,129 | 97,941.53 | 12,888,258 | 2,299,104 | 2,213,942 | 71,847 | 69,185.69 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 932,640 | 932,640 | 8,515,280 | 94,376 | 90,248 | 94,376 | 90,248 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 931,907 | 931,907 | 8,513,814 | 93,643 | 89,515 | 93,643 | 89,515 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 948,511 | 316,170.33 | 8,561,022 | 98,491 | 94,363 | 32,830.33 | 31,454.33 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 1,039,061 | 1,039,061 | 8,882,122 | 184,179 | 179,907 | 184,179 | 179,907 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 1,375,089 | 52,888.04 | 9,414,178 | 408,120 | 403,534 | 15,696.92 | 15,520.54 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 1,339,711 | 66,985.55 | 9,475,422 | 387,737 | 383,224 | 19,386.85 | 19,161.20 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 1,257,504 | 83,833.60 | 9,225,008 | 334,354 | 329,872 | 22,290.27 | 21,991.47 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 1,270,084 | 12,700.84 | 9,172,168 | 434,915 | 430,787 | 4,349.15 | 4,307.87 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,191,741 | 11,917.41 | 9,019,482 | 356,534 | 352,406 | 3,565.34 | 3,524.06 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 1,178,994 | 1,178,994 | 8,991,988 | 342,398 | 257,236 | 342,398 | 257,236 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 1,032,183 | 1,032,183 | 8,684,366 | 195,686 | 191,558 | 195,686 | 191,558 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 1,112,058 | 34,751.81 | 9,354,116 | 253,284 | 249,156 | 7,915.12 | 7,786.12 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 930,979 | 930,979 | 8,493,958 | 94,402 | 90,274 | 94,402 | 90,274 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 992,245 | 31,007.66 | 9,114,490 | 148,964 | 144,836 | 4,655.12 | 4,526.12 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 929,758 | 929,758 | 8,491,516 | 93,642 | 89,514 | 93,642 | 89,514 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 1,176,916 | 1,176,916 | 8,991,832 | 340,282 | 255,120 | 340,282 | 255,120 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 2,436,401 | 76,137.53 | 12,008,802 | 1,577,570 | 1,492,408 | 49,299.06 | 46,637.75 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 1,218,650 | 1,218,650 | 9,075,300 | 382,016 | 296,854 | 382,016 | 296,854 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 847,684 | 847,684 | 8,321,368 | 12,602 | 8,474 | 12,602 | 8,474 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 1,273,713 | 12,737.13 | 9,165,426 | 439,556 | 435,428 | 4,395.56 | 4,354.28 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,105,481 | 34,546.28 | 8,828,962 | 271,324 | 267,196 | 8,478.88 | 8,349.88 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 1,269,350 | 12,693.50 | 9,156,700 | 435,193 | 431,065 | 4,351.93 | 4,310.65 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 1,267,881 | 12,678.81 | 9,171,762 | 432,674 | 428,546 | 4,326.74 | 4,285.46 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 1,028,398 | 1,028,398 | 8,674,796 | 191,914 | 187,786 | 191,914 | 187,786 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 847,576 | 847,576 | 8,311,152 | 12,589 | 8,461 | 12,589 | 8,461 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 936,728 | 936,728 | 8,539,456 | 95,949 | 91,821 | 95,949 | 91,821 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 931,879 | 931,879 | 8,529,758 | 93,306 | 89,178 | 93,306 | 89,178 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 1,082,448 | 1,082,448 | 8,792,896 | 246,468 | 159,814 | 246,468 | 159,814 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 1,171,950 | 36,623.44 | 8,961,900 | 278,721 | 274,714 | 8,710.03 | 8,584.81 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 1,203,701 | 50,154.21 | 9,043,402 | 321,094 | 317,087 | 13,378.92 | 13,211.96 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 4,025,617 | 40,256.17 | 16,283,234 | 3,176,734 | 3,091,460 | 31,767.34 | 30,914.60 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 1,392,543 | 13,925.43 | 9,431,086 | 555,275 | 551,147 | 5,552.75 | 5,511.47 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 967,210 | 967,210 | 8,558,420 | 131,381 | 127,253 | 131,381 | 127,253 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 1,210,200 | 37,818.75 | 9,056,400 | 314,741 | 310,734 | 9,835.66 | 9,710.44 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 1,175,383 | 1,175,383 | 8,982,766 | 339,655 | 254,493 | 339,655 | 254,493 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 1,217,117 | 1,217,117 | 9,066,234 | 381,389 | 296,227 | 381,389 | 296,227 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 1,187,088 | 47,483.52 | 9,020,176 | 349,711 | 345,583 | 13,988.44 | 13,823.32 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 1,237,855 | 49,514.20 | 9,111,710 | 356,992 | 352,985 | 14,279.68 | 14,119.40 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,210,279 | 1,210,279 | 9,058,558 | 373,645 | 288,483 | 373,645 | 288,483 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 1,012,278 | 1,012,278 | 8,662,556 | 175,644 | 90,482 | 175,644 | 90,482 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 846,137 | 846,137 | 8,316,274 | 11,923 | 7,795 | 11,923 | 7,795 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 1,178,981 | 1,178,981 | 8,991,962 | 342,385 | 257,223 | 342,385 | 257,223 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 1,219,504 | 1,219,504 | 9,073,008 | 383,369 | 298,207 | 383,369 | 298,207 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 1,212,347 | 1,212,347 | 9,058,694 | 375,751 | 290,589 | 375,751 | 290,589 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 1,011,034 | 1,011,034 | 8,656,068 | 174,899 | 89,737 | 174,899 | 89,737 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,270,272 | 12,702.72 | 9,166,544 | 436,039 | 431,911 | 4,360.39 | 4,319.11 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 1,267,546 | 12,675.46 | 9,169,092 | 432,358 | 428,230 | 4,323.58 | 4,282.30 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 1,191,089 | 11,910.89 | 9,004,178 | 356,894 | 352,766 | 3,568.94 | 3,527.66 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,190,703 | 11,907.03 | 9,021,406 | 355,458 | 351,330 | 3,554.58 | 3,513.30 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 7,557,880 | 75,578.80 | 21,735,760 | 6,722,599 | 6,636,702 | 67,225.99 | 66,367.02 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,340,081 | 104,377.53 | 13,300,162 | 2,504,915 | 2,419,408 | 78,278.59 | 75,606.50 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 859,005 | 859,005 | 8,368,010 | 20,485 | 16,378 | 20,485 | 16,378 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 858,118 | 858,118 | 8,366,236 | 19,598 | 15,491 | 19,598 | 15,491 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 950,419 | 316,806.33 | 8,564,838 | 100,132 | 95,769 | 33,377.33 | 31,923 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 963,274 | 963,274 | 8,730,548 | 108,142 | 103,635 | 108,142 | 103,635 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 1,391,636 | 53,524.46 | 9,447,272 | 425,195 | 420,488 | 16,353.65 | 16,172.62 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 1,352,169 | 67,608.45 | 9,500,338 | 401,252 | 396,309 | 20,062.60 | 19,815.45 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 1,269,048 | 84,603.20 | 9,248,096 | 345,901 | 341,188 | 23,060.07 | 22,745.87 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 1,211,515 | 12,115.15 | 9,055,030 | 376,346 | 372,118 | 3,763.46 | 3,721.18 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,133,172 | 11,331.72 | 8,902,344 | 297,965 | 293,737 | 2,979.65 | 2,937.37 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 1,188,123 | 1,188,123 | 9,010,246 | 351,386 | 265,879 | 351,386 | 265,879 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 878,593 | 878,593 | 8,377,186 | 41,826 | 37,719 | 41,826 | 37,719 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 1,110,355 | 34,698.59 | 9,350,710 | 251,439 | 247,211 | 7,857.47 | 7,725.34 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 857,344 | 857,344 | 8,346,688 | 20,511 | 16,404 | 20,511 | 16,404 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 1,065,614 | 33,300.44 | 9,261,228 | 222,191 | 217,963 | 6,943.47 | 6,811.34 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 855,969 | 855,969 | 8,343,938 | 19,597 | 15,490 | 19,597 | 15,490 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,183,689 | 1,183,689 | 9,005,378 | 346,914 | 261,407 | 346,914 | 261,407 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 2,491,754 | 77,867.31 | 12,119,508 | 1,632,781 | 1,547,274 | 51,024.41 | 48,352.31 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 1,223,671 | 1,223,671 | 9,085,342 | 386,896 | 301,389 | 386,896 | 301,389 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 848,619 | 848,619 | 8,323,238 | 13,281 | 8,929 | 13,281 | 8,929 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 1,215,144 | 12,151.44 | 9,048,288 | 380,987 | 376,759 | 3,809.87 | 3,767.59 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,036,440 | 32,388.75 | 8,690,880 | 202,283 | 198,055 | 6,321.34 | 6,189.22 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 1,210,781 | 12,107.81 | 9,039,562 | 376,624 | 372,396 | 3,766.24 | 3,723.96 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 1,209,312 | 12,093.12 | 9,054,624 | 374,105 | 369,877 | 3,741.05 | 3,698.77 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 874,777 | 874,777 | 8,367,554 | 38,023 | 33,916 | 38,023 | 33,916 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 848,511 | 848,511 | 8,313,022 | 13,268 | 8,916 | 13,268 | 8,916 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 863,107 | 863,107 | 8,392,214 | 22,058 | 17,951 | 22,058 | 17,951 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 857,854 | 857,854 | 8,381,708 | 19,281 | 15,053 | 19,281 | 15,053 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 1,242,966 | 1,242,966 | 9,113,932 | 406,750 | 319,944 | 406,750 | 319,944 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 1,104,538 | 34,516.81 | 8,827,076 | 211,157 | 206,809 | 6,598.66 | 6,462.78 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 1,133,886 | 47,245.25 | 8,903,772 | 251,019 | 246,792 | 10,459.12 | 10,283 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 4,077,107 | 40,771.07 | 16,386,214 | 3,228,224 | 3,142,484 | 32,282.24 | 31,424.84 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 1,334,801 | 13,348.01 | 9,315,602 | 497,533 | 493,305 | 4,975.33 | 4,933.05 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 892,994 | 892,994 | 8,409,988 | 57,165 | 52,937 | 57,165 | 52,937 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 1,145,476 | 35,796.12 | 8,926,952 | 249,992 | 245,555 | 7,812.25 | 7,673.59 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 1,181,864 | 1,181,864 | 8,995,728 | 346,136 | 260,629 | 346,136 | 260,629 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 1,221,846 | 1,221,846 | 9,075,692 | 386,118 | 300,611 | 386,118 | 300,611 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 1,123,061 | 44,922.44 | 8,892,122 | 285,684 | 281,456 | 11,427.36 | 11,258.24 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 1,170,165 | 46,806.60 | 8,976,330 | 289,009 | 284,661 | 11,560.36 | 11,386.44 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,218,801 | 1,218,801 | 9,075,602 | 382,026 | 296,519 | 382,026 | 296,519 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 939,058 | 939,058 | 8,516,116 | 102,283 | 16,776 | 102,283 | 16,776 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 846,836 | 846,836 | 8,317,672 | 12,622 | 8,149 | 12,622 | 8,149 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 1,188,110 | 1,188,110 | 9,010,220 | 351,373 | 265,866 | 351,373 | 265,866 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 1,226,727 | 1,226,727 | 9,087,454 | 390,451 | 304,944 | 390,451 | 304,944 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 1,223,225 | 1,223,225 | 9,080,450 | 386,488 | 300,981 | 386,488 | 300,981 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 937,814 | 937,814 | 8,509,628 | 101,538 | 16,031 | 101,538 | 16,031 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,211,703 | 12,117.03 | 9,049,406 | 377,470 | 373,242 | 3,774.70 | 3,732.42 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 1,208,977 | 12,089.77 | 9,051,954 | 373,789 | 369,561 | 3,737.89 | 3,695.61 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 1,132,520 | 11,325.20 | 8,887,040 | 298,325 | 294,097 | 2,983.25 | 2,940.97 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,132,134 | 11,321.34 | 8,904,268 | 296,889 | 292,661 | 2,968.89 | 2,926.61 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 2,451,282 | 76,602.56 | 12,038,564 | 1,592,331 | 1,506,636 | 49,760.34 | 47,082.38 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 1,156,514 | 1,156,514 | 8,951,028 | 319,888 | 234,193 | 319,888 | 234,193 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 1,037,665 | 1,037,665 | 8,713,330 | 201,039 | 115,344 | 201,039 | 115,344 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 847,866 | 847,866 | 8,321,732 | 12,678 | 8,550 | 12,678 | 8,550 |
| rtree | retained | 100 | len | 1 / call | 1 | 847,777 | 847,777 | 8,311,554 | 12,684 | 8,556 | 12,684 | 8,556 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,928,873 | 39,288.73 | 16,089,746 | 3,080,619 | 2,995,317 | 30,806.19 | 29,953.17 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,961,800 | 61,306.25 | 11,059,600 | 1,102,849 | 1,017,154 | 34,464.03 | 31,786.06 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 1,036,607 | 1,036,607 | 8,735,214 | 198,769 | 113,074 | 198,769 | 113,074 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 1,036,607 | 1,036,607 | 8,735,214 | 198,769 | 113,074 | 198,769 | 113,074 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 937,874 | 937,874 | 8,513,748 | 101,248 | 15,553 | 101,248 | 15,553 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 939,065 | 939,065 | 8,540,130 | 101,227 | 15,532 | 101,227 | 15,532 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 1,035,416 | 1,035,416 | 8,708,832 | 198,790 | 113,095 | 198,790 | 113,095 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 943,619 | 943,619 | 8,583,238 | 104,335 | 100,063 | 104,335 | 100,063 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 939,075 | 939,075 | 8,574,150 | 100,780 | 96,508 | 100,780 | 96,508 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 1,094,721 | 10,947.21 | 8,887,442 | 256,024 | 251,752 | 2,560.24 | 2,517.52 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 1,019,152 | 10,191.52 | 8,736,304 | 180,455 | 176,183 | 1,804.55 | 1,761.83 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 1,018,795 | 10,187.95 | 8,735,590 | 180,098 | 175,826 | 1,800.98 | 1,758.26 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 1,401,764 | 14,017.64 | 9,501,528 | 563,067 | 558,795 | 5,630.67 | 5,587.95 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 1,000,023 | 10,000.23 | 8,698,046 | 161,326 | 157,054 | 1,613.26 | 1,570.54 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 945,707 | 945,707 | 8,587,414 | 107,029 | 102,757 | 107,029 | 102,757 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 937,052 | 937,052 | 8,570,104 | 99,216 | 94,944 | 99,216 | 94,944 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 988,155 | 988,155 | 8,672,310 | 129,178 | 124,906 | 129,178 | 124,906 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 2,438,539 | 76,204.34 | 12,013,078 | 1,579,568 | 1,493,552 | 49,361.50 | 46,673.50 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 1,313,601 | 1,313,601 | 9,265,202 | 476,833 | 390,938 | 476,833 | 390,938 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 1,197,214 | 1,197,214 | 9,032,428 | 360,446 | 274,551 | 360,446 | 274,551 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 848,513 | 848,513 | 8,323,026 | 13,176 | 8,824 | 13,176 | 8,824 |
| rtree | stable | 100 | len | 1 / call | 1 | 848,424 | 848,424 | 8,312,848 | 13,182 | 8,830 | 13,182 | 8,830 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,064,029 | 40,640.29 | 16,360,058 | 3,215,775 | 3,130,031 | 32,157.75 | 31,300.31 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 2,134,183 | 66,693.22 | 11,404,366 | 1,275,212 | 1,189,196 | 39,850.38 | 37,162.38 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 1,196,581 | 1,196,581 | 9,055,162 | 358,601 | 272,706 | 358,601 | 272,706 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 1,196,581 | 1,196,581 | 9,055,162 | 358,601 | 272,706 | 358,601 | 272,706 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 937,497 | 937,497 | 8,512,994 | 100,729 | 14,834 | 100,729 | 14,834 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 938,688 | 938,688 | 8,539,376 | 100,708 | 14,813 | 100,708 | 14,813 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 1,195,390 | 1,195,390 | 9,028,780 | 358,622 | 272,727 | 358,622 | 272,727 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 945,260 | 945,260 | 8,586,520 | 105,834 | 101,100 | 105,834 | 101,100 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 859,700 | 859,700 | 8,415,400 | 21,405 | 16,550 | 21,405 | 16,550 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 1,103,600 | 11,036 | 8,905,200 | 264,761 | 260,027 | 2,647.61 | 2,600.27 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 1,031,304 | 10,313.04 | 8,760,608 | 192,465 | 187,731 | 1,924.65 | 1,877.31 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 1,027,754 | 10,277.54 | 8,753,508 | 188,915 | 184,181 | 1,889.15 | 1,841.81 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,459,265 | 14,592.65 | 9,616,530 | 620,426 | 615,692 | 6,204.26 | 6,156.92 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 1,014,151 | 10,141.51 | 8,726,302 | 175,312 | 170,578 | 1,753.12 | 1,705.78 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 947,838 | 947,838 | 8,591,676 | 109,018 | 104,284 | 109,018 | 104,284 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 857,677 | 857,677 | 8,411,354 | 19,841 | 14,986 | 19,841 | 14,986 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 991,756 | 991,756 | 8,679,512 | 132,885 | 128,030 | 132,885 | 128,030 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 944,456 | 944,456 | 8,504,912 | 109,469 | 105,197 | 109,469 | 105,197 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 995,895 | 9,958.95 | 8,607,790 | 160,908 | 156,636 | 1,609.08 | 1,566.36 |
| set | retained | 100 | any-first | 1 / keys | 1 | 944,438 | 944,438 | 8,504,876 | 109,451 | 105,179 | 109,451 | 105,179 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 995,875 | 9,958.75 | 8,607,750 | 160,888 | 156,616 | 1,608.88 | 1,566.16 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,946,691 | 19,466.91 | 10,513,382 | 1,111,666 | 1,026,098 | 11,116.66 | 10,260.98 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,410,505 | 44,078.28 | 9,441,010 | 575,480 | 489,912 | 17,983.75 | 15,309.75 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 926,154 | 926,154 | 8,472,308 | 91,129 | 5,967 | 91,129 | 5,967 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 1,065,626 | 33,300.81 | 9,271,252 | 206,636 | 202,364 | 6,457.38 | 6,323.88 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 1,063,462 | 33,233.19 | 9,266,924 | 204,472 | 200,200 | 6,389.75 | 6,256.25 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 2,078,664 | 20,786.64 | 10,779,328 | 1,244,469 | 1,157,584 | 12,444.69 | 11,575.84 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 2,964,572 | 29,645.72 | 12,557,144 | 2,141,837 | 2,056,269 | 21,418.37 | 20,562.69 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 1,744,651 | 17,446.51 | 10,119,302 | 913,811 | 826,799 | 9,138.11 | 8,267.99 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,494,534 | 24,945.34 | 11,629,068 | 1,671,685 | 1,586,117 | 16,716.85 | 15,861.17 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,381,632 | 43,176 | 9,899,264 | 542,991 | 457,423 | 16,968.47 | 14,294.47 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,726,058 | 53,939.31 | 10,588,116 | 887,417 | 801,849 | 27,731.78 | 25,057.78 |
| set | retained | 100 | find-first | 1 / keys | 1 | 944,423 | 944,423 | 8,506,846 | 109,417 | 105,145 | 109,417 | 105,145 |
| set | retained | 100 | find-last | 100 / keys | 1 | 995,575 | 9,955.75 | 8,609,150 | 160,569 | 156,297 | 1,605.69 | 1,562.97 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 995,202 | 9,952.02 | 8,608,404 | 160,657 | 156,385 | 1,606.57 | 1,563.85 |
| set | retained | 100 | first | 1 / call | 1 | 944,824 | 944,824 | 8,509,648 | 109,799 | 105,527 | 109,799 | 105,527 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 994,024 | 9,940.24 | 8,606,048 | 159,867 | 155,595 | 1,598.67 | 1,555.95 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 994,791 | 9,947.91 | 8,615,582 | 160,558 | 156,286 | 1,605.58 | 1,562.86 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 2,961,776 | 29,617.76 | 12,551,552 | 2,126,645 | 2,039,581 | 21,266.45 | 20,395.81 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 1,065,180 | 33,286.88 | 9,260,360 | 206,285 | 202,013 | 6,446.41 | 6,312.91 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 1,046,819 | 32,713.09 | 9,223,638 | 203,417 | 199,145 | 6,356.78 | 6,223.28 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,406,165 | 43,942.66 | 9,948,330 | 547,213 | 461,645 | 17,100.41 | 14,426.41 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,750,756 | 54,711.12 | 10,637,512 | 891,804 | 806,236 | 27,868.88 | 25,194.88 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 1,026,557 | 1,026,557 | 8,691,114 | 189,923 | 104,355 | 189,923 | 104,355 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 1,743,844 | 17,438.44 | 10,121,688 | 912,966 | 825,954 | 9,129.66 | 8,259.54 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,491,027 | 24,910.27 | 11,626,054 | 1,667,249 | 1,581,681 | 16,672.49 | 15,816.81 |
| set | retained | 100 | is-empty | 1 / call | 1 | 847,655 | 847,655 | 8,321,310 | 12,573 | 8,445 | 12,573 | 8,445 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 956,179 | 38,247.16 | 8,540,358 | 121,048 | 116,776 | 4,841.92 | 4,671.04 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 995,901 | 9,959.01 | 8,609,802 | 161,744 | 157,472 | 1,617.44 | 1,574.72 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 957,497 | 29,921.78 | 8,532,994 | 123,340 | 119,068 | 3,854.38 | 3,720.88 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 966,422 | 30,200.69 | 8,568,844 | 131,215 | 126,943 | 4,100.47 | 3,966.97 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 1,003,193 | 10,031.93 | 8,632,386 | 168,960 | 164,688 | 1,689.60 | 1,646.88 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 960,538 | 30,016.81 | 8,547,076 | 126,305 | 122,033 | 3,947.03 | 3,813.53 |
| set | retained | 100 | last | 1 / call | 1 | 948,958 | 948,958 | 8,515,916 | 113,952 | 109,680 | 113,952 | 109,680 |
| set | retained | 100 | len | 1 / call | 1 | 847,569 | 847,569 | 8,311,138 | 12,582 | 8,454 | 12,582 | 8,454 |
| set | retained | 100 | new-empty | 1 / call | 1 | 1,092,728 | 1,092,728 | 8,801,456 | 258,590 | 171,936 | 258,590 | 171,936 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 3,224,180 | 100,755.62 | 13,076,360 | 2,367,856 | 2,282,288 | 73,995.50 | 71,321.50 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 3,205,773 | 100,180.41 | 13,037,546 | 2,350,621 | 2,265,053 | 73,456.91 | 70,782.91 |
| set | retained | 100 | populate | 100 / entry | 1 | 2,669,243 | 26,692.43 | 13,570,486 | 1,820,989 | 1,735,731 | 18,209.89 | 17,357.31 |
| set | retained | 100 | range-empty | 1 / call | 1 | 943,354 | 943,354 | 8,506,708 | 109,178 | 104,906 | 109,178 | 104,906 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 970,813 | 30,337.91 | 8,577,626 | 135,047 | 130,775 | 4,220.22 | 4,086.72 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 978,673 | 30,583.53 | 8,601,346 | 141,315 | 137,043 | 4,416.09 | 4,282.59 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 971,888 | 30,371.50 | 8,587,776 | 134,530 | 130,258 | 4,204.06 | 4,070.56 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 978,697 | 30,584.28 | 8,609,394 | 141,263 | 136,991 | 4,414.47 | 4,280.97 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 844,709 | 844,709 | 8,317,418 | 9,578 | 5,450 | 9,578 | 5,450 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 1,555,868 | 48,620.88 | 10,247,736 | 696,916 | 611,348 | 21,778.62 | 19,104.62 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 3,244,464 | 101,389.50 | 13,624,928 | 2,385,512 | 2,299,944 | 74,547.25 | 71,873.25 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,291,169 | 42,911.69 | 15,204,338 | 3,455,666 | 3,370,098 | 34,556.66 | 33,700.98 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 1,539,813 | 48,119.16 | 10,211,626 | 696,392 | 610,824 | 21,762.25 | 19,088.25 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 3,253,030 | 101,657.19 | 13,638,060 | 2,394,116 | 2,308,548 | 74,816.12 | 72,142.12 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,381,933 | 43,185.41 | 9,907,866 | 542,820 | 457,252 | 16,963.12 | 14,289.12 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,726,359 | 53,948.72 | 10,596,718 | 887,246 | 801,678 | 27,726.44 | 25,052.44 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 1,072,053 | 10,720.53 | 8,770,106 | 237,820 | 233,548 | 2,378.20 | 2,335.48 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 956,770 | 29,899.06 | 8,539,540 | 122,537 | 118,265 | 3,829.28 | 3,695.78 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 960,322 | 30,010.06 | 8,554,644 | 125,134 | 120,862 | 3,910.44 | 3,776.94 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 2,501,453 | 25,014.53 | 11,622,906 | 1,670,708 | 1,583,696 | 16,707.08 | 15,836.96 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 5,656,381 | 28,281.90 | 24,580,762 | 4,008,877 | 3,837,741 | 20,044.38 | 19,188.71 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 951,832 | 951,832 | 8,519,664 | 116,589 | 112,086 | 116,589 | 112,086 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 1,006,848 | 10,068.48 | 8,629,696 | 171,605 | 167,102 | 1,716.05 | 1,671.02 |
| set | stable | 100 | any-first | 1 / keys | 1 | 951,814 | 951,814 | 8,519,628 | 116,571 | 112,068 | 116,571 | 112,068 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 1,006,828 | 10,068.28 | 8,629,656 | 171,585 | 167,082 | 1,715.85 | 1,670.82 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,136,664 | 21,366.64 | 10,893,328 | 1,301,382 | 1,215,621 | 13,013.82 | 12,156.21 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,595,712 | 49,866 | 9,811,424 | 760,430 | 674,669 | 23,763.44 | 21,083.41 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 927,486 | 927,486 | 8,474,972 | 92,194 | 6,822 | 92,194 | 6,822 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 1,203,207 | 37,600.22 | 9,546,414 | 344,081 | 339,599 | 10,752.53 | 10,612.47 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 1,201,043 | 37,532.59 | 9,542,086 | 341,917 | 337,435 | 10,684.91 | 10,544.84 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 2,042,762 | 20,427.62 | 10,707,524 | 1,208,567 | 1,121,179 | 12,085.67 | 11,211.79 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 3,244,477 | 32,444.77 | 13,116,954 | 2,421,621 | 2,335,692 | 24,216.21 | 23,356.92 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 1,903,055 | 19,030.55 | 10,436,110 | 1,072,215 | 984,848 | 10,722.15 | 9,848.48 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,155,610 | 31,556.10 | 12,951,220 | 2,332,640 | 2,246,711 | 23,326.40 | 22,467.11 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,667,065 | 52,095.78 | 10,470,130 | 828,167 | 742,406 | 25,880.22 | 23,200.19 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 1,843,251 | 57,601.59 | 10,822,502 | 1,004,353 | 918,592 | 31,386.03 | 28,706 |
| set | stable | 100 | find-first | 1 / keys | 1 | 951,799 | 951,799 | 8,521,598 | 116,537 | 112,034 | 116,537 | 112,034 |
| set | stable | 100 | find-last | 100 / keys | 1 | 1,006,528 | 10,065.28 | 8,631,056 | 171,266 | 166,763 | 1,712.66 | 1,667.63 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 1,006,155 | 10,061.55 | 8,630,310 | 171,354 | 166,851 | 1,713.54 | 1,668.51 |
| set | stable | 100 | first | 1 / call | 1 | 952,200 | 952,200 | 8,524,400 | 116,919 | 112,416 | 116,919 | 112,416 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 1,004,741 | 10,047.41 | 8,627,482 | 170,584 | 165,960 | 1,705.84 | 1,659.60 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 1,005,508 | 10,055.08 | 8,637,016 | 171,275 | 166,651 | 1,712.75 | 1,666.51 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 3,218,365 | 32,183.65 | 13,064,730 | 2,383,234 | 2,295,825 | 23,832.34 | 22,958.25 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 1,202,761 | 37,586.28 | 9,535,522 | 343,730 | 339,248 | 10,741.56 | 10,601.50 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 1,184,400 | 37,012.50 | 9,498,800 | 340,862 | 336,380 | 10,651.94 | 10,511.88 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,691,357 | 52,854.91 | 10,518,714 | 832,269 | 746,508 | 26,008.41 | 23,328.38 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 1,866,681 | 58,333.78 | 10,869,362 | 1,007,593 | 921,832 | 31,487.28 | 28,807.25 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 1,193,539 | 1,193,539 | 9,025,078 | 356,648 | 270,887 | 356,648 | 270,887 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 1,909,242 | 19,092.42 | 10,452,484 | 1,078,364 | 990,997 | 10,783.64 | 9,909.97 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,146,738 | 31,467.38 | 12,937,476 | 2,322,839 | 2,236,910 | 23,228.39 | 22,369.10 |
| set | stable | 100 | is-empty | 1 / call | 1 | 848,646 | 848,646 | 8,323,292 | 13,323 | 8,971 | 13,323 | 8,971 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 964,097 | 38,563.88 | 8,556,194 | 128,966 | 124,342 | 5,158.64 | 4,973.68 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 1,006,618 | 10,066.18 | 8,631,236 | 172,461 | 167,837 | 1,724.61 | 1,678.37 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 965,415 | 30,169.22 | 8,548,830 | 131,258 | 126,634 | 4,101.81 | 3,957.31 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 974,932 | 30,466.62 | 8,585,864 | 139,725 | 134,997 | 4,366.41 | 4,218.66 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 1,014,061 | 10,140.61 | 8,654,122 | 179,828 | 175,100 | 1,798.28 | 1,751 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 968,647 | 30,270.22 | 8,563,294 | 134,414 | 129,686 | 4,200.44 | 4,052.69 |
| set | stable | 100 | last | 1 / call | 1 | 876,531 | 876,531 | 8,371,062 | 41,384 | 36,656 | 41,384 | 36,656 |
| set | stable | 100 | len | 1 / call | 1 | 848,560 | 848,560 | 8,313,120 | 13,332 | 8,980 | 13,332 | 8,980 |
| set | stable | 100 | new-empty | 1 / call | 1 | 1,244,117 | 1,244,117 | 9,104,234 | 409,979 | 323,026 | 409,979 | 323,026 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 3,548,162 | 110,880.06 | 13,724,324 | 2,691,702 | 2,605,941 | 84,115.69 | 81,435.66 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 3,521,098 | 110,034.31 | 13,668,196 | 2,665,810 | 2,580,049 | 83,306.56 | 80,626.53 |
| set | stable | 100 | populate | 100 / entry | 1 | 3,075,629 | 30,756.29 | 14,383,258 | 2,227,375 | 2,141,651 | 22,273.75 | 21,416.51 |
| set | stable | 100 | range-empty | 1 / call | 1 | 870,494 | 870,494 | 8,360,988 | 36,318 | 31,694 | 36,318 | 31,694 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 979,509 | 30,609.66 | 8,595,018 | 143,743 | 139,119 | 4,491.97 | 4,347.47 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 987,985 | 30,874.53 | 8,619,970 | 150,627 | 145,899 | 4,707.09 | 4,559.34 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 980,590 | 30,643.44 | 8,605,180 | 143,232 | 138,608 | 4,476 | 4,331.50 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 987,119 | 30,847.47 | 8,626,238 | 149,685 | 144,957 | 4,677.66 | 4,529.91 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 845,499 | 845,499 | 8,318,998 | 10,368 | 5,895 | 10,368 | 5,895 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,788,176 | 55,880.50 | 10,712,352 | 929,088 | 843,327 | 29,034 | 26,353.97 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 3,568,446 | 111,513.94 | 14,272,892 | 2,709,358 | 2,623,597 | 84,667.44 | 81,987.41 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,765,623 | 47,656.23 | 16,153,246 | 3,929,863 | 3,844,102 | 39,298.63 | 38,441.02 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,772,121 | 55,378.78 | 10,676,242 | 928,564 | 842,803 | 29,017.62 | 26,337.59 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 3,577,012 | 111,781.62 | 14,286,024 | 2,717,962 | 2,632,201 | 84,936.31 | 82,256.28 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,667,366 | 52,105.19 | 10,478,732 | 827,996 | 742,235 | 25,874.88 | 23,194.84 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 1,843,552 | 57,611 | 10,831,104 | 1,004,182 | 918,421 | 31,380.69 | 28,700.66 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 1,082,770 | 10,827.70 | 8,791,540 | 248,537 | 243,913 | 2,485.37 | 2,439.13 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 964,688 | 30,146.50 | 8,555,376 | 130,455 | 125,831 | 4,076.72 | 3,932.22 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 968,431 | 30,263.47 | 8,570,862 | 133,243 | 128,515 | 4,163.84 | 4,016.09 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 2,653,660 | 26,536.60 | 11,927,320 | 1,822,915 | 1,735,548 | 18,229.15 | 17,355.48 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 6,534,042 | 32,670.21 | 26,336,084 | 4,886,296 | 4,714,438 | 24,431.48 | 23,572.19 |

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
- Runner: `4190765a49d47e7785cab21a02de3abf773e7689b78238774f19fd6e37d788e0`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `9ab5c3c3230df5aea3c04ccf0cc973acbb5d3f4b270a80f3309a9065d43457c5` (the stored gzip bytes); generator SHA-256: `dbeca839d4d68f23daf9ecf8408c826bdd4d919436be2eed336ced1bae0d8a9e`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Target | Bytes | SHA-256 |
|---|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | wasm64 | 1,048,311 | `7432db63788a3da3dd9400971843b9b26a6b7af1be13f0dd7b6f180623eeddf4` |
| [append-log-stable](artifacts/append-log-stable.wasm) | wasm64 | 1,048,732 | `d70e1b692fc4b2f9a687d5d187a9bc17e5ff407fe99f05d93c328530bfd079e2` |
| [blob-retained](artifacts/blob-retained.wasm) | wasm64 | 1,000,117 | `455a4507243dadd6b40c22f255cc7391cef60ba62fcc645ccee62e89b5381b5e` |
| [blob-stable](artifacts/blob-stable.wasm) | wasm64 | 999,786 | `67321018a75301ce811f788164a6febc18c64c3949aaac7cf0e4cd48c26cbb07` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | wasm64 | 1,043,551 | `347afac9c5325d65d3dd67d3c3f54a86905be49f6256c7b7887fe8ad3e8db646` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | wasm64 | 1,043,604 | `308db2e89cdef517a74eca0a26ebb08e355b92204c45fe8fd3e5ed9b35d7bdb7` |
| [cell-retained](artifacts/cell-retained.wasm) | wasm64 | 999,251 | `40acc4b6bfb1ecd00fc96de374061082496395073853201669ff901df45d7fe3` |
| [cell-stable](artifacts/cell-stable.wasm) | wasm64 | 999,296 | `2148fcefe549d3f2d5fdbb5c2edce01f386c5691891df5f8413c99439429e0f2` |
| [deque-retained](artifacts/deque-retained.wasm) | wasm64 | 1,048,241 | `98649ef73e54fd0481255573258b2c9ce942969eff34477b11a70f6a7148000c` |
| [deque-stable](artifacts/deque-stable.wasm) | wasm64 | 1,048,286 | `15a0fb0fac6b914bd8047e7a0932f91fe6cec7092b39dadecf38f526b3d15237` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | wasm64 | 1,123,721 | `ad928b14df837245b138159c3e74468e7332cdcc57d377ea38bbd0a6190f3f89` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | wasm64 | 1,123,774 | `134a67b2418eeb5c36d7b47a85b20aa1578877ef3fa117134008b9713e012b14` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | wasm64 | 1,101,858 | `cac85c34bcff81a13dd21e8b46cd22c335a3f6a0b4d2013115268af68d12f6e4` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | wasm64 | 1,101,911 | `55ab88f053f6098587026a7553d53eca60ca46a9d1dbeedc69120308e4779a00` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | wasm64 | 1,044,982 | `8cf954cca9f06aacf80df2ef089343667768aa7a0d282c3a92f37b5ca1426776` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | wasm64 | 1,045,027 | `5d191b927ba73a1c2e6031a3c9993e444cbebd63887b6329c3bb9b733a0459d1` |
| [map-retained](artifacts/map-retained.wasm) | wasm64 | 1,290,229 | `019ad71f45d2d0f641c060b58092a95ecf0834af0ce0e1692965ae3bbfc3771a` |
| [map-stable](artifacts/map-stable.wasm) | wasm64 | 1,289,191 | `fd66dd2ce72a1947693c6ea9fb8c552237c2ab574b9dda83447121918bf84433` |
| [node-store-retained](artifacts/node-store-retained.wasm) | wasm64 | 1,112,761 | `7d652b1ecd6358ccb84b0ffc1003afdb604515de1e6c45aa8e2e3114910693f2` |
| [node-store-stable](artifacts/node-store-stable.wasm) | wasm64 | 1,112,816 | `7a23559d16ff7d028b501d321df4dc5aad292b25153fd7e0a5efa924ba2e0ba4` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | wasm64 | 1,107,672 | `98b9decbace93284540a72f18fc14bace92cd59eba80b71b69dbda6974cb1b94` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | wasm64 | 1,108,150 | `9f0511258c70bfdac5b27b50c0f7a1442fbc45e012586d9d99b70a919371c4f1` |
| [rtree-retained](artifacts/rtree-retained.wasm) | wasm64 | 1,027,087 | `a581671733d2a67bd7e63fdb4190c3b21d1425524d5b26faa4d447b29e6008b5` |
| [rtree-stable](artifacts/rtree-stable.wasm) | wasm64 | 1,027,111 | `c5892d710cb6cad62a9df00210d9cb2e3187fdce8acfe0c574e59a3db7395c9c` |
| [set-retained](artifacts/set-retained.wasm) | wasm64 | 1,213,949 | `0590ca948e9d1f76c70aa45722dcbd44b43e19cb801af1a2c3ec8ed4d148b424` |
| [set-stable](artifacts/set-stable.wasm) | wasm64 | 1,214,021 | `01350dd597ff9d08242c670dcc8e722ff4d3e8ba64a9e332a90602337b3b9a5b` |
