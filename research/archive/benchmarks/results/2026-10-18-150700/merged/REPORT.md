# cdk-rsx collection API benchmark — 2026-10-18 15:12:33 UTC

Focused configuration (complete for the selected cases): 1,024 cases, 1,024 verified samples, 1,026 measured canister messages; 1 trial(s) per case. Sizes: 100. Placements: retained, stable.

Raw verified outputs and per-message snapshots: [api.json.gz](api.json.gz). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 1,206,981 | 37,718.16 | 9,549,962 | 352,537 | 267,275 | 11,016.78 | 8,352.34 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 1,013,463 | 1,013,463 | 8,664,926 | 178,783 | 93,521 | 178,783 | 93,521 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 846,237 | 846,237 | 8,330,474 | 12,088 | 8,234 | 12,088 | 8,234 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,024,697 | 32,021.78 | 9,179,394 | 170,310 | 166,456 | 5,322.19 | 5,201.75 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 928,639 | 928,639 | 8,489,278 | 94,016 | 90,162 | 94,016 | 90,162 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 846,478 | 846,478 | 8,324,956 | 12,316 | 8,462 | 12,316 | 8,462 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 846,097 | 846,097 | 8,318,194 | 12,090 | 8,236 | 12,090 | 8,236 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 941,672 | 18,464.16 | 8,525,344 | 106,954 | 103,100 | 2,097.14 | 2,021.57 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 951,548 | 9,515.48 | 8,545,096 | 116,830 | 112,976 | 1,168.30 | 1,129.76 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 941,665 | 18,464.02 | 8,525,330 | 106,947 | 103,093 | 2,097 | 2,021.43 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 951,541 | 9,515.41 | 8,545,082 | 116,823 | 112,969 | 1,168.23 | 1,129.69 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 940,398 | 18,439.18 | 8,524,796 | 106,985 | 103,131 | 2,097.75 | 2,022.18 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 949,813 | 9,498.13 | 8,543,626 | 116,861 | 113,007 | 1,168.61 | 1,130.07 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 925,200 | 925,200 | 8,478,400 | 92,917 | 89,063 | 92,917 | 89,063 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 934,140 | 29,191.88 | 8,496,280 | 101,857 | 98,003 | 3,183.03 | 3,062.59 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 947,445 | 9,474.45 | 8,512,890 | 115,257 | 111,403 | 1,152.57 | 1,114.03 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 933,659 | 29,176.84 | 8,485,318 | 101,471 | 97,617 | 3,170.97 | 3,050.53 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 953,201 | 29,787.53 | 8,544,402 | 98,949 | 95,095 | 3,092.16 | 2,971.72 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 927,948 | 927,948 | 8,493,896 | 93,799 | 89,945 | 93,799 | 89,945 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 927,742 | 927,742 | 8,493,484 | 93,625 | 89,771 | 93,625 | 89,771 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 948,871 | 9,488.71 | 8,525,742 | 114,817 | 110,963 | 1,148.17 | 1,109.63 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 933,575 | 29,174.22 | 8,503,150 | 101,216 | 97,362 | 3,163 | 3,042.56 |
| append-log | retained | 100 | len | 1 / call | 1 | 846,011 | 846,011 | 8,308,022 | 12,099 | 8,245 | 12,099 | 8,245 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 846,218 | 846,218 | 8,328,436 | 12,088 | 8,234 | 12,088 | 8,234 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 1,678,493 | 16,784.93 | 11,588,986 | 758,221 | 673,117 | 7,582.21 | 6,731.17 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 1,059,705 | 10,597.05 | 8,753,410 | 224,529 | 139,267 | 2,245.29 | 1,392.67 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 1,025,522 | 32,047.56 | 8,685,044 | 190,346 | 105,084 | 5,948.31 | 3,283.88 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 929,529 | 929,529 | 8,493,058 | 94,353 | 9,091 | 94,353 | 9,091 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 1,013,382 | 1,013,382 | 8,660,764 | 178,206 | 92,944 | 178,206 | 92,944 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 843,974 | 843,974 | 8,315,948 | 11,691 | 7,837 | 11,691 | 7,837 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 952,299 | 29,759.34 | 8,532,598 | 98,582 | 94,728 | 3,080.69 | 2,960.25 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 933,198 | 116,649.75 | 8,494,396 | 95,237 | 91,383 | 11,904.62 | 11,422.88 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 1,352,340 | 42,260.62 | 9,840,680 | 496,567 | 411,009 | 15,517.72 | 12,844.03 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 1,171,441 | 1,171,441 | 8,980,882 | 339,117 | 253,537 | 339,117 | 253,537 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 844,673 | 844,673 | 8,327,346 | 12,663 | 8,491 | 12,663 | 8,491 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,024,439 | 32,013.72 | 9,178,878 | 168,723 | 164,573 | 5,272.59 | 5,142.91 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 926,780 | 926,780 | 8,485,560 | 94,513 | 90,341 | 94,513 | 90,341 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 844,697 | 844,697 | 8,321,394 | 12,891 | 8,719 | 12,891 | 8,719 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 844,537 | 844,537 | 8,315,074 | 12,665 | 8,493 | 12,665 | 8,493 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 939,363 | 18,418.88 | 8,520,726 | 107,001 | 102,829 | 2,098.06 | 2,016.25 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 949,063 | 9,490.63 | 8,540,126 | 116,701 | 112,529 | 1,167.01 | 1,125.29 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 939,356 | 18,418.75 | 8,520,712 | 106,994 | 102,822 | 2,097.92 | 2,016.12 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 949,056 | 9,490.56 | 8,540,112 | 116,694 | 112,522 | 1,166.94 | 1,125.22 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 941,626 | 18,463.25 | 8,527,252 | 107,010 | 102,847 | 2,098.24 | 2,016.61 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 950,865 | 9,508.65 | 8,545,730 | 116,710 | 112,547 | 1,167.10 | 1,125.47 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 924,715 | 924,715 | 8,477,430 | 93,404 | 89,232 | 93,404 | 89,232 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 933,303 | 29,165.72 | 8,494,606 | 101,992 | 97,820 | 3,187.25 | 3,056.88 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 946,348 | 9,463.48 | 8,510,696 | 115,128 | 110,956 | 1,151.28 | 1,109.56 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 932,914 | 29,153.56 | 8,483,828 | 101,694 | 97,522 | 3,177.94 | 3,047.56 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 954,564 | 29,830.12 | 8,547,128 | 100,513 | 96,341 | 3,141.03 | 3,010.66 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 926,208 | 926,208 | 8,490,416 | 94,198 | 90,026 | 94,198 | 90,026 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 927,156 | 927,156 | 8,492,312 | 93,900 | 89,728 | 93,900 | 89,728 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 946,603 | 9,466.03 | 8,521,206 | 114,688 | 110,516 | 1,146.88 | 1,105.16 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 932,738 | 29,148.06 | 8,501,476 | 101,351 | 97,179 | 3,167.22 | 3,036.84 |
| append-log | stable | 100 | len | 1 / call | 1 | 844,451 | 844,451 | 8,304,902 | 12,674 | 8,502 | 12,674 | 8,502 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 844,654 | 844,654 | 8,325,308 | 12,663 | 8,491 | 12,663 | 8,491 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 1,774,801 | 17,748.01 | 11,781,602 | 855,066 | 769,626 | 8,550.66 | 7,696.26 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 1,211,689 | 12,116.89 | 9,057,378 | 378,652 | 293,072 | 3,786.52 | 2,930.72 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 1,182,237 | 36,944.91 | 8,998,474 | 349,200 | 263,620 | 10,912.50 | 8,238.12 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 928,152 | 928,152 | 8,490,304 | 95,115 | 9,535 | 95,115 | 9,535 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 1,171,780 | 1,171,780 | 8,977,560 | 338,743 | 253,163 | 338,743 | 253,163 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 843,577 | 843,577 | 8,315,154 | 12,266 | 8,094 | 12,266 | 8,094 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 953,662 | 29,801.94 | 8,535,324 | 100,146 | 95,974 | 3,129.56 | 2,999.19 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 931,900 | 116,487.50 | 8,491,800 | 95,755 | 91,706 | 11,969.38 | 11,463.25 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 1,014,671 | 1,014,671 | 8,653,342 | 185,034 | 99,874 | 185,034 | 99,874 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 2,714,098 | 169.63 | 44,054,196 | 396,163 | 310,770 | 24.76 | 19.42 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 921,670 | 921,670 | 8,465,340 | 92,692 | 7,906 | 92,692 | 7,906 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 843,993 | 843,993 | 8,323,986 | 11,787 | 8,008 | 11,787 | 8,008 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 945,389 | 9,453.89 | 8,528,778 | 118,884 | 114,742 | 1,188.84 | 1,147.42 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 933,485 | 9,334.85 | 8,504,970 | 106,980 | 102,838 | 1,069.80 | 1,028.38 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 929,350 | 14,521.09 | 8,496,700 | 103,079 | 98,937 | 1,610.61 | 1,545.89 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 838,188 | 838,188 | 8,324,376 | 13,332 | 9,553 | 13,332 | 9,553 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 929,577 | 18,591.54 | 8,507,154 | 103,670 | 99,528 | 2,073.40 | 1,990.56 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 841,822 | 841,822 | 8,329,644 | 12,171 | 8,392 | 12,171 | 8,392 |
| blob | retained | 100 | finish | 1 / call | 1 | 1,003,602 | 1,003,602 | 8,629,204 | 174,624 | 89,838 | 174,624 | 89,838 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 917,088 | 917,088 | 8,456,176 | 92,656 | 7,870 | 92,656 | 7,870 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 836,468 | 836,468 | 8,298,936 | 12,062 | 8,283 | 12,062 | 8,283 |
| blob | retained | 100 | len | 1 / call | 1 | 836,381 | 836,381 | 8,288,762 | 12,070 | 8,291 | 12,070 | 8,291 |
| blob | retained | 100 | populate | 100 / byte | 1 | 1,245,385 | 12,453.85 | 9,336,770 | 390,810 | 305,578 | 3,908.10 | 3,055.78 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 928,079 | 58,004.94 | 8,486,158 | 102,258 | 98,116 | 6,391.12 | 6,132.25 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 836,984 | 836,984 | 8,303,968 | 12,476 | 8,697 | 12,476 | 8,697 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 928,231 | 14,503.61 | 8,486,462 | 103,030 | 98,888 | 1,609.84 | 1,545.12 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 928,814 | 9,288.14 | 8,487,628 | 103,379 | 99,237 | 1,033.79 | 992.37 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 928,457 | 18,569.14 | 8,486,914 | 102,636 | 98,494 | 2,052.72 | 1,969.88 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 835,730 | 835,730 | 8,315,460 | 13,149 | 9,370 | 13,149 | 9,370 |
| blob | retained | 100 | stats | 1 / call | 1 | 838,599 | 838,599 | 8,297,198 | 11,995 | 8,216 | 11,995 | 8,216 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 1,175,258 | 1,175,258 | 8,974,516 | 342,490 | 257,055 | 342,490 | 257,055 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 2,870,658 | 179.42 | 44,367,316 | 552,255 | 466,542 | 34.52 | 29.16 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 925,565 | 925,565 | 8,473,130 | 93,458 | 8,363 | 93,458 | 8,363 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 846,174 | 846,174 | 8,328,348 | 12,154 | 8,180 | 12,154 | 8,180 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 939,928 | 9,399.28 | 8,517,856 | 116,345 | 111,894 | 1,163.45 | 1,118.94 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 928,024 | 9,280.24 | 8,494,048 | 104,441 | 99,990 | 1,044.41 | 999.90 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 923,795 | 14,434.30 | 8,485,590 | 100,212 | 95,761 | 1,565.81 | 1,496.27 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 837,390 | 837,390 | 8,322,780 | 13,971 | 9,883 | 13,971 | 9,883 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 924,565 | 18,491.30 | 8,497,130 | 101,146 | 96,695 | 2,022.92 | 1,933.90 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 834,424 | 834,424 | 8,314,848 | 12,801 | 8,713 | 12,801 | 8,713 |
| blob | stable | 100 | finish | 1 / call | 1 | 1,007,463 | 1,007,463 | 8,636,926 | 175,356 | 90,261 | 175,356 | 90,261 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 916,080 | 916,080 | 8,454,160 | 93,422 | 8,327 | 93,422 | 8,327 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 836,195 | 836,195 | 8,298,390 | 12,484 | 8,510 | 12,484 | 8,510 |
| blob | stable | 100 | len | 1 / call | 1 | 836,108 | 836,108 | 8,288,216 | 12,492 | 8,518 | 12,492 | 8,518 |
| blob | stable | 100 | populate | 100 / byte | 1 | 1,230,637 | 12,306.37 | 9,307,274 | 376,260 | 290,692 | 3,762.60 | 2,906.92 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 922,678 | 57,667.38 | 8,475,356 | 99,948 | 95,497 | 6,246.75 | 5,968.56 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 835,849 | 835,849 | 8,301,698 | 13,119 | 9,031 | 13,119 | 9,031 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 923,114 | 14,423.66 | 8,476,228 | 100,384 | 95,933 | 1,568.50 | 1,498.95 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 923,574 | 9,235.74 | 8,477,148 | 100,844 | 96,393 | 1,008.44 | 963.93 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 923,056 | 18,461.12 | 8,476,112 | 100,326 | 95,875 | 2,006.52 | 1,917.50 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 835,416 | 835,416 | 8,314,832 | 13,773 | 9,685 | 13,773 | 9,685 |
| blob | stable | 100 | stats | 1 / call | 1 | 838,326 | 838,326 | 8,296,652 | 12,417 | 8,443 | 12,417 | 8,443 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 842,944 | 842,944 | 8,311,888 | 12,108 | 8,254 | 12,108 | 8,254 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 1,006,123 | 1,006,123 | 8,632,246 | 175,258 | 90,129 | 175,258 | 90,129 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 1,039,043 | 32,470.09 | 9,218,086 | 184,090 | 179,883 | 5,752.81 | 5,621.34 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 930,851 | 930,851 | 8,503,702 | 98,692 | 94,475 | 98,692 | 94,475 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 1,026,503 | 32,078.22 | 9,193,006 | 171,550 | 167,343 | 5,360.94 | 5,229.47 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 13,587,948 | 3,317.37 | 99,341,896 | 9,474,259 | 9,469,777 | 2,313.05 | 2,311.96 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 930,467 | 930,467 | 8,502,934 | 98,308 | 94,091 | 98,308 | 94,091 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 1,011,984 | 31,624.50 | 9,159,968 | 177,434 | 91,952 | 5,544.81 | 2,873.50 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 1,178,640 | 36,832.50 | 9,493,280 | 344,090 | 258,608 | 10,752.81 | 8,081.50 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 846,699 | 846,699 | 8,311,398 | 12,045 | 8,191 | 12,045 | 8,191 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 1,007,978 | 1,007,978 | 8,653,956 | 182,766 | 97,274 | 182,766 | 97,274 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 932,296 | 932,296 | 8,502,592 | 100,175 | 14,683 | 100,175 | 14,683 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 1,015,004 | 1,015,004 | 8,668,008 | 182,883 | 97,391 | 182,883 | 97,391 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 836,804 | 836,804 | 8,299,608 | 12,099 | 8,245 | 12,099 | 8,245 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 842,939 | 842,939 | 8,311,878 | 12,103 | 8,249 | 12,103 | 8,249 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 1,093,350 | 1,093,350 | 8,814,700 | 263,290 | 176,722 | 263,290 | 176,722 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 1,666,099 | 16,660.99 | 11,564,198 | 748,005 | 662,560 | 7,480.05 | 6,625.60 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 1,093,485 | 1,093,485 | 8,818,970 | 263,387 | 176,819 | 263,387 | 176,819 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 844,891 | 844,891 | 8,315,782 | 12,754 | 8,591 | 12,754 | 8,591 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 1,007,934 | 1,007,934 | 8,635,868 | 176,070 | 90,632 | 176,070 | 90,632 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 1,033,160 | 32,286.25 | 9,206,320 | 175,879 | 171,477 | 5,496.22 | 5,358.66 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 929,502 | 929,502 | 8,501,004 | 96,264 | 91,738 | 96,264 | 91,738 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 1,020,620 | 31,894.38 | 9,181,240 | 163,339 | 158,937 | 5,104.34 | 4,966.78 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 12,884,292 | 3,145.58 | 97,934,584 | 8,770,890 | 8,766,099 | 2,141.33 | 2,140.16 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 929,118 | 929,118 | 8,500,236 | 95,880 | 91,354 | 95,880 | 91,354 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 1,085,800 | 33,931.25 | 9,307,600 | 249,859 | 164,172 | 7,808.09 | 5,130.38 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 1,321,576 | 41,299.25 | 9,779,152 | 485,635 | 399,948 | 15,176.09 | 12,498.38 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 847,161 | 847,161 | 8,312,322 | 12,691 | 8,528 | 12,691 | 8,528 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 1,162,154 | 1,162,154 | 8,962,308 | 340,323 | 254,513 | 340,323 | 254,513 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 1,011,134 | 1,011,134 | 8,660,268 | 177,934 | 92,133 | 177,934 | 92,133 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 1,173,502 | 1,173,502 | 8,985,004 | 340,302 | 254,501 | 340,302 | 254,501 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 833,520 | 833,520 | 8,293,040 | 12,758 | 8,586 | 12,758 | 8,586 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 844,886 | 844,886 | 8,315,772 | 12,749 | 8,586 | 12,749 | 8,586 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 1,239,544 | 1,239,544 | 9,107,088 | 407,722 | 320,872 | 407,722 | 320,872 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 1,766,932 | 17,669.32 | 11,765,864 | 848,329 | 762,548 | 8,483.29 | 7,625.48 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 1,239,679 | 1,239,679 | 9,111,358 | 407,819 | 320,969 | 407,819 | 320,969 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 1,015,682 | 10,156.82 | 8,651,364 | 186,851 | 101,309 | 1,868.51 | 1,013.09 |
| cell | retained | 100 | get | 100 / byte | 1 | 927,245 | 9,272.45 | 8,470,490 | 99,321 | 95,107 | 993.21 | 951.07 |
| cell | retained | 100 | populate | 1 / set | 1 | 1,044,680 | 1,044,680 | 8,737,360 | 193,843 | 108,631 | 193,843 | 108,631 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 1,032,871 | 1,032,871 | 9,019,742 | 188,005 | 102,577 | 188,005 | 102,577 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 1,027,971 | 1,027,971 | 8,879,942 | 186,800 | 101,258 | 186,800 | 101,258 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 1,010,032 | 1,010,032 | 8,636,064 | 182,942 | 97,753 | 182,942 | 97,753 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 1,029,104 | 1,029,104 | 9,004,208 | 184,379 | 98,837 | 184,379 | 98,837 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 1,023,430 | 1,023,430 | 8,862,860 | 183,041 | 97,512 | 183,041 | 97,512 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 1,018,108 | 1,018,108 | 8,752,216 | 183,698 | 98,156 | 183,698 | 98,156 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 1,176,369 | 11,763.69 | 8,972,738 | 345,689 | 259,844 | 3,456.89 | 2,598.44 |
| cell | stable | 100 | get | 100 / byte | 1 | 928,293 | 9,282.93 | 8,472,586 | 98,317 | 93,800 | 983.17 | 938 |
| cell | stable | 100 | populate | 1 / set | 1 | 1,198,711 | 1,198,711 | 9,045,422 | 348,082 | 262,534 | 348,082 | 262,534 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 1,194,042 | 1,194,042 | 9,342,084 | 347,472 | 261,621 | 347,472 | 261,621 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 1,186,897 | 1,186,897 | 9,197,794 | 346,396 | 260,545 | 346,396 | 260,545 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 1,173,518 | 1,173,518 | 8,963,036 | 344,009 | 258,625 | 344,009 | 258,625 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 1,187,227 | 1,187,227 | 9,320,454 | 341,864 | 256,013 | 341,864 | 256,013 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 1,179,991 | 1,179,991 | 9,175,982 | 340,893 | 255,042 | 340,893 | 255,042 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 1,177,590 | 1,177,590 | 9,071,180 | 341,529 | 255,691 | 341,529 | 255,691 |
| deque | retained | 100 | back | 1 / entry | 1 | 927,427 | 927,427 | 8,472,854 | 93,496 | 89,642 | 93,496 | 89,642 |
| deque | retained | 100 | front | 1 / entry | 1 | 927,420 | 927,420 | 8,474,840 | 93,470 | 89,616 | 93,470 | 89,616 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,023,747 | 31,992.09 | 9,177,494 | 169,360 | 165,506 | 5,292.50 | 5,172.06 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 928,619 | 928,619 | 8,489,238 | 93,996 | 90,142 | 93,996 | 90,142 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 846,441 | 846,441 | 8,324,882 | 12,279 | 8,425 | 12,279 | 8,425 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 846,072 | 846,072 | 8,318,144 | 12,065 | 8,211 | 12,065 | 8,211 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 941,719 | 18,465.08 | 8,525,438 | 107,001 | 103,147 | 2,098.06 | 2,022.49 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 951,595 | 9,515.95 | 8,545,190 | 116,877 | 113,023 | 1,168.77 | 1,130.23 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 941,712 | 18,464.94 | 8,525,424 | 106,994 | 103,140 | 2,097.92 | 2,022.35 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 951,588 | 9,515.88 | 8,545,176 | 116,870 | 113,016 | 1,168.70 | 1,130.16 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 940,445 | 18,440.10 | 8,524,890 | 107,032 | 103,178 | 2,098.67 | 2,023.10 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 949,860 | 9,498.60 | 8,543,720 | 116,908 | 113,054 | 1,169.08 | 1,130.54 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 925,249 | 925,249 | 8,478,498 | 92,966 | 89,112 | 92,966 | 89,112 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 934,191 | 29,193.47 | 8,496,382 | 101,908 | 98,054 | 3,184.62 | 3,064.19 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 947,528 | 9,475.28 | 8,513,056 | 115,340 | 111,486 | 1,153.40 | 1,114.86 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 933,742 | 29,179.44 | 8,485,484 | 101,554 | 97,700 | 3,173.56 | 3,053.12 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 953,236 | 29,788.62 | 8,544,472 | 98,984 | 95,130 | 3,093.25 | 2,972.81 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 927,978 | 927,978 | 8,493,956 | 93,829 | 89,975 | 93,829 | 89,975 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 927,772 | 927,772 | 8,493,544 | 93,655 | 89,801 | 93,655 | 89,801 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 948,920 | 9,489.20 | 8,525,840 | 114,866 | 111,012 | 1,148.66 | 1,110.12 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 933,606 | 29,175.19 | 8,503,212 | 101,247 | 97,393 | 3,163.97 | 3,043.53 |
| deque | retained | 100 | len | 1 / call | 1 | 845,984 | 845,984 | 8,307,968 | 12,072 | 8,218 | 12,072 | 8,218 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 1,187,908 | 37,122.12 | 9,001,816 | 334,210 | 249,000 | 10,444.06 | 7,781.25 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 1,012,140 | 1,012,140 | 8,650,280 | 178,133 | 92,923 | 178,133 | 92,923 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 1,198,124 | 37,441.38 | 9,024,248 | 344,407 | 259,197 | 10,762.72 | 8,099.91 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 1,012,531 | 1,012,531 | 8,653,062 | 178,477 | 93,267 | 178,477 | 93,267 |
| deque | retained | 100 | populate | 100 / entry | 1 | 1,592,720 | 15,927.20 | 11,417,440 | 738,819 | 653,902 | 7,388.19 | 6,539.02 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 1,176,123 | 36,753.84 | 9,494,246 | 343,738 | 258,528 | 10,741.81 | 8,079 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 1,010,949 | 1,010,949 | 8,665,898 | 177,934 | 92,724 | 177,934 | 92,724 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 1,191,861 | 37,245.66 | 9,527,722 | 359,457 | 274,247 | 11,233.03 | 8,570.22 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 1,011,472 | 1,011,472 | 8,668,944 | 178,438 | 93,228 | 178,438 | 93,228 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 925,747 | 925,747 | 8,479,494 | 93,464 | 89,610 | 93,464 | 89,610 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 953,042 | 29,782.56 | 8,534,084 | 99,325 | 95,471 | 3,103.91 | 2,983.47 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 933,942 | 116,742.75 | 8,495,884 | 95,981 | 92,127 | 11,997.62 | 11,515.88 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 1,058,860 | 10,588.60 | 8,755,720 | 224,711 | 139,501 | 2,247.11 | 1,395.01 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 1,024,447 | 32,013.97 | 8,686,894 | 190,298 | 105,088 | 5,946.81 | 3,284 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 1,012,177 | 1,012,177 | 8,662,354 | 178,028 | 92,818 | 178,028 | 92,818 |
| deque | stable | 100 | back | 1 / entry | 1 | 925,864 | 925,864 | 8,469,728 | 93,961 | 89,789 | 93,961 | 89,789 |
| deque | stable | 100 | front | 1 / entry | 1 | 925,857 | 925,857 | 8,471,714 | 93,935 | 89,763 | 93,935 | 89,763 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,023,482 | 31,983.81 | 9,176,964 | 167,773 | 163,623 | 5,242.91 | 5,113.22 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 926,732 | 926,732 | 8,485,464 | 94,382 | 90,210 | 94,382 | 90,210 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 844,632 | 844,632 | 8,321,264 | 12,743 | 8,571 | 12,743 | 8,571 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 844,499 | 844,499 | 8,314,998 | 12,520 | 8,348 | 12,520 | 8,348 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 939,382 | 18,419.25 | 8,520,764 | 106,937 | 102,765 | 2,096.80 | 2,015 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 949,082 | 9,490.82 | 8,540,164 | 116,637 | 112,465 | 1,166.37 | 1,124.65 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 939,375 | 18,419.12 | 8,520,750 | 106,930 | 102,758 | 2,096.67 | 2,014.86 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 949,075 | 9,490.75 | 8,540,150 | 116,630 | 112,458 | 1,166.30 | 1,124.58 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 941,451 | 18,459.82 | 8,526,902 | 107,057 | 102,894 | 2,099.16 | 2,017.53 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 950,690 | 9,506.90 | 8,545,380 | 116,757 | 112,594 | 1,167.57 | 1,125.94 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 925,003 | 925,003 | 8,478,006 | 93,453 | 89,281 | 93,453 | 89,281 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 933,593 | 29,174.78 | 8,495,186 | 102,043 | 97,871 | 3,188.84 | 3,058.47 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 946,670 | 9,466.70 | 8,511,340 | 115,211 | 111,039 | 1,152.11 | 1,110.39 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 933,236 | 29,163.62 | 8,484,472 | 101,777 | 97,605 | 3,180.53 | 3,050.16 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 954,090 | 29,815.31 | 8,546,180 | 100,659 | 96,487 | 3,145.59 | 3,015.22 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 926,206 | 926,206 | 8,490,412 | 94,117 | 89,945 | 94,117 | 89,945 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 927,902 | 927,902 | 8,493,804 | 93,943 | 89,771 | 93,943 | 89,771 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 946,620 | 9,466.20 | 8,521,240 | 114,626 | 110,454 | 1,146.26 | 1,104.54 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 933,008 | 29,156.50 | 8,502,016 | 101,382 | 97,210 | 3,168.19 | 3,037.81 |
| deque | stable | 100 | len | 1 / call | 1 | 844,411 | 844,411 | 8,304,822 | 12,527 | 8,355 | 12,527 | 8,355 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 1,345,069 | 42,033.41 | 9,316,138 | 492,188 | 406,660 | 15,380.88 | 12,708.12 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 1,090,730 | 1,090,730 | 8,807,460 | 258,751 | 173,223 | 258,751 | 173,223 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 1,352,084 | 42,252.62 | 9,332,168 | 499,188 | 413,660 | 15,599.62 | 12,926.88 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 1,170,995 | 1,170,995 | 8,969,990 | 339,001 | 253,473 | 339,001 | 253,473 |
| deque | stable | 100 | populate | 100 / entry | 1 | 1,690,303 | 16,903.03 | 11,612,606 | 835,645 | 750,392 | 8,356.45 | 7,503.92 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 1,322,965 | 41,342.66 | 9,787,930 | 488,490 | 402,984 | 15,265.31 | 12,593.25 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 1,171,330 | 1,171,330 | 8,986,660 | 338,272 | 252,753 | 338,272 | 252,753 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 1,335,510 | 41,734.69 | 9,815,020 | 501,016 | 415,510 | 15,656.75 | 12,984.69 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 1,171,750 | 1,171,750 | 8,989,500 | 338,673 | 253,154 | 338,673 | 253,154 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 925,501 | 925,501 | 8,479,002 | 93,951 | 89,779 | 93,951 | 89,779 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 953,896 | 29,809.25 | 8,535,792 | 101,000 | 96,828 | 3,156.25 | 3,025.88 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 933,301 | 116,662.62 | 8,494,602 | 96,274 | 92,225 | 12,034.25 | 11,528.12 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 1,210,812 | 12,108.12 | 9,059,624 | 378,723 | 293,195 | 3,787.23 | 2,931.95 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 1,181,130 | 36,910.31 | 9,000,260 | 349,041 | 263,513 | 10,907.53 | 8,234.78 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 1,170,543 | 1,170,543 | 8,979,086 | 338,454 | 252,926 | 338,454 | 252,926 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 938,635 | 938,635 | 8,493,270 | 107,672 | 103,455 | 107,672 | 103,455 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 1,070,929 | 1,070,929 | 8,757,858 | 239,966 | 235,749 | 239,966 | 235,749 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 1,070,981 | 1,070,981 | 8,757,962 | 240,018 | 235,801 | 240,018 | 235,801 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 945,140 | 945,140 | 8,506,280 | 114,177 | 109,960 | 114,177 | 109,960 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 1,319,238 | 13,192.38 | 9,258,476 | 488,459 | 402,967 | 4,884.59 | 4,029.67 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,060,045 | 33,126.41 | 8,740,090 | 229,044 | 143,552 | 7,157.62 | 4,486 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 932,688 | 932,688 | 8,515,376 | 98,698 | 94,472 | 98,698 | 94,472 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 932,540 | 932,540 | 8,515,080 | 98,550 | 94,324 | 98,550 | 94,324 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 1,069,549 | 10,695.49 | 8,771,098 | 239,440 | 235,223 | 2,394.40 | 2,352.23 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,071,085 | 10,710.85 | 8,778,170 | 240,938 | 236,721 | 2,409.38 | 2,367.21 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 1,015,930 | 1,015,930 | 8,665,860 | 183,847 | 98,355 | 183,847 | 98,355 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 932,317 | 932,317 | 8,498,634 | 100,695 | 15,203 | 100,695 | 15,203 |
| hash-map | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,017,087 | 1,017,087 | 8,684,174 | 183,097 | 97,596 | 183,097 | 97,596 |
| hash-map | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,098,087 | 68,630.44 | 9,086,174 | 264,327 | 178,959 | 16,520.44 | 11,184.94 |
| hash-map | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,184,864 | 37,027 | 9,517,728 | 350,452 | 264,970 | 10,951.62 | 8,280.31 |
| hash-map | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,033,591 | 258,397.75 | 8,765,182 | 199,182 | 113,681 | 49,795.50 | 28,420.25 |
| hash-map | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,362,626 | 21,291.03 | 10,385,252 | 525,008 | 439,554 | 8,203.25 | 6,868.03 |
| hash-map | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,208,768 | 37,774 | 9,565,536 | 374,356 | 288,874 | 11,698.62 | 9,027.31 |
| hash-map | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 1,018,404 | 1,018,404 | 8,686,808 | 184,414 | 98,913 | 184,414 | 98,913 |
| hash-map | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 1,121,175 | 70,073.44 | 9,132,350 | 287,415 | 202,047 | 17,963.44 | 12,627.94 |
| hash-map | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 1,232,006 | 38,500.19 | 9,612,012 | 397,594 | 312,112 | 12,424.81 | 9,753.50 |
| hash-map | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 1,039,147 | 259,786.75 | 8,776,294 | 204,738 | 119,237 | 51,184.50 | 29,809.25 |
| hash-map | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 1,460,510 | 22,820.47 | 10,581,020 | 622,892 | 537,438 | 9,732.69 | 8,397.47 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,208,257 | 37,758.03 | 9,552,514 | 373,707 | 288,225 | 11,678.34 | 9,007.03 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 947,594 | 947,594 | 8,513,188 | 115,490 | 111,273 | 115,490 | 111,273 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 1,069,433 | 1,069,433 | 8,756,866 | 239,232 | 235,015 | 239,232 | 235,015 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 1,078,975 | 10,789.75 | 8,775,950 | 248,774 | 244,557 | 2,487.74 | 2,445.57 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 1,071,805 | 10,718.05 | 8,769,610 | 241,528 | 237,311 | 2,415.28 | 2,373.11 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 1,038,633 | 32,457.28 | 9,207,266 | 183,775 | 179,568 | 5,742.97 | 5,611.50 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 930,856 | 930,856 | 8,493,712 | 98,792 | 94,575 | 98,792 | 94,575 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 934,369 | 934,369 | 8,520,738 | 99,814 | 95,588 | 99,814 | 95,588 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 932,914 | 932,914 | 8,517,828 | 99,183 | 94,957 | 99,183 | 94,957 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 1,023,400 | 31,981.25 | 9,176,800 | 184,255 | 180,048 | 5,757.97 | 5,626.50 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 930,226 | 930,226 | 8,492,452 | 98,623 | 94,406 | 98,623 | 94,406 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 1,015,312 | 1,015,312 | 8,668,624 | 183,191 | 97,699 | 183,191 | 97,699 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,256,661 | 39,270.66 | 9,649,322 | 401,746 | 316,264 | 12,554.56 | 9,883.25 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 1,016,533 | 1,016,533 | 8,671,066 | 184,412 | 98,920 | 184,412 | 98,920 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,016,629 | 1,016,629 | 8,671,258 | 184,508 | 99,016 | 184,508 | 99,016 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 842,921 | 842,921 | 8,311,842 | 12,085 | 8,231 | 12,085 | 8,231 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 1,071,521 | 10,715.21 | 8,761,042 | 241,320 | 237,103 | 2,413.20 | 2,371.03 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,059,467 | 33,108.34 | 8,750,934 | 172,509 | 168,175 | 5,390.91 | 5,255.47 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 1,069,941 | 10,699.41 | 8,757,882 | 239,740 | 235,523 | 2,397.40 | 2,355.23 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 1,069,409 | 10,694.09 | 8,774,818 | 239,262 | 235,045 | 2,392.62 | 2,350.45 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 842,833 | 842,833 | 8,301,666 | 12,092 | 8,238 | 12,092 | 8,238 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 1,079,687 | 1,079,687 | 8,787,374 | 249,627 | 163,059 | 249,627 | 163,059 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,138,510 | 21,385.10 | 12,509,020 | 1,285,160 | 1,199,738 | 12,851.60 | 11,997.38 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 1,013,779 | 1,013,779 | 8,659,558 | 182,468 | 96,976 | 182,468 | 96,976 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 1,015,000 | 1,015,000 | 8,662,000 | 183,689 | 98,197 | 183,689 | 98,197 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,023,767 | 1,023,767 | 8,685,534 | 191,646 | 106,154 | 191,646 | 106,154 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 936,167 | 936,167 | 8,510,334 | 104,046 | 18,554 | 104,046 | 18,554 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 1,015,996 | 1,015,996 | 8,671,992 | 183,856 | 98,364 | 183,856 | 98,364 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 932,392 | 932,392 | 8,504,784 | 100,713 | 15,221 | 100,713 | 15,221 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 842,224 | 842,224 | 8,308,448 | 11,321 | 7,467 | 11,321 | 7,467 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 1,015,327 | 1,015,327 | 8,664,654 | 183,244 | 97,752 | 183,244 | 97,752 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 1,016,081 | 1,016,081 | 8,666,162 | 184,459 | 98,967 | 184,459 | 98,967 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 1,023,689 | 1,023,689 | 8,681,378 | 191,606 | 106,114 | 191,606 | 106,114 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 935,624 | 935,624 | 8,505,248 | 104,002 | 18,510 | 104,002 | 18,510 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,207,985 | 37,749.53 | 9,559,970 | 373,611 | 288,129 | 11,675.34 | 9,004.03 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,071,400 | 10,714 | 8,768,800 | 241,123 | 236,906 | 2,411.23 | 2,369.06 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 1,069,060 | 10,690.60 | 8,772,120 | 238,932 | 234,715 | 2,389.32 | 2,347.15 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 1,015,979 | 1,015,979 | 8,669,958 | 183,858 | 98,366 | 183,858 | 98,366 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 1,017,192 | 1,017,192 | 8,672,384 | 185,071 | 99,579 | 185,071 | 99,579 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 1,071,177 | 10,711.77 | 8,764,354 | 240,938 | 236,721 | 2,409.38 | 2,367.21 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,070,508 | 10,705.08 | 8,781,016 | 240,323 | 236,106 | 2,403.23 | 2,361.06 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 942,084 | 942,084 | 8,500,168 | 110,042 | 105,491 | 110,042 | 105,491 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 1,086,815 | 1,086,815 | 8,789,630 | 254,773 | 250,222 | 254,773 | 250,222 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 1,086,867 | 1,086,867 | 8,789,734 | 254,825 | 250,274 | 254,825 | 250,274 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 949,455 | 949,455 | 8,514,910 | 117,413 | 112,862 | 117,413 | 112,862 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 1,311,421 | 13,114.21 | 9,242,842 | 479,341 | 393,515 | 4,793.41 | 3,935.15 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,223,008 | 38,219 | 9,066,016 | 390,928 | 305,102 | 12,216.50 | 9,534.44 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 933,274 | 933,274 | 8,516,548 | 100,192 | 95,641 | 100,192 | 95,641 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 933,126 | 933,126 | 8,516,252 | 100,044 | 95,493 | 100,044 | 95,493 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 1,086,017 | 10,860.17 | 8,804,034 | 254,264 | 249,713 | 2,542.64 | 2,497.13 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,087,553 | 10,875.53 | 8,811,106 | 255,762 | 251,211 | 2,557.62 | 2,512.11 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 1,178,312 | 1,178,312 | 8,990,624 | 345,150 | 259,324 | 345,150 | 259,324 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 1,015,039 | 1,015,039 | 8,664,078 | 182,338 | 96,512 | 182,338 | 96,512 |
| hash-map | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,177,515 | 1,177,515 | 9,005,030 | 344,433 | 258,607 | 344,433 | 258,607 |
| hash-map | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,280,895 | 80,055.94 | 9,451,790 | 445,812 | 359,986 | 27,863.25 | 22,499.12 |
| hash-map | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,389,560 | 43,423.75 | 9,927,120 | 553,192 | 467,380 | 17,287.25 | 14,605.62 |
| hash-map | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,198,049 | 299,512.25 | 9,094,098 | 364,490 | 278,664 | 91,122.50 | 69,666 |
| hash-map | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,608,310 | 25,129.84 | 10,876,620 | 769,971 | 684,170 | 12,030.80 | 10,690.16 |
| hash-map | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,408,568 | 44,017.75 | 9,965,136 | 572,200 | 486,388 | 17,881.25 | 15,199.62 |
| hash-map | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 1,178,526 | 1,178,526 | 9,007,052 | 345,444 | 259,618 | 345,444 | 259,618 |
| hash-map | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 1,299,087 | 81,192.94 | 9,488,174 | 464,004 | 378,178 | 29,000.25 | 23,636.12 |
| hash-map | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 1,427,336 | 44,604.25 | 10,002,672 | 590,968 | 505,156 | 18,467.75 | 15,786.12 |
| hash-map | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 1,202,381 | 300,595.25 | 9,102,762 | 368,822 | 282,996 | 92,205.50 | 70,749 |
| hash-map | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 1,687,462 | 26,366.59 | 11,034,924 | 849,123 | 763,322 | 13,267.55 | 11,926.91 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,407,059 | 43,970.59 | 9,950,118 | 571,332 | 485,506 | 17,854.12 | 15,172.06 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 952,585 | 952,585 | 8,523,170 | 118,619 | 114,068 | 118,619 | 114,068 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 1,085,897 | 1,085,897 | 8,789,794 | 254,052 | 249,501 | 254,052 | 249,501 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 1,095,439 | 10,954.39 | 8,808,878 | 263,594 | 259,043 | 2,635.94 | 2,590.43 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 1,088,269 | 10,882.69 | 8,802,538 | 256,348 | 251,797 | 2,563.48 | 2,517.97 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 1,093,305 | 34,165.78 | 9,316,610 | 236,685 | 232,134 | 7,396.41 | 7,254.19 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 933,396 | 933,396 | 8,498,792 | 100,253 | 95,702 | 100,253 | 95,702 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 935,905 | 935,905 | 8,523,810 | 101,303 | 96,752 | 101,303 | 96,752 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 934,127 | 934,127 | 8,520,254 | 100,788 | 96,237 | 100,788 | 96,237 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 1,077,503 | 33,671.97 | 9,285,006 | 237,165 | 232,614 | 7,411.41 | 7,269.19 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 932,766 | 932,766 | 8,497,532 | 100,084 | 95,533 | 100,084 | 95,533 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,177,694 | 1,177,694 | 8,993,388 | 344,494 | 258,668 | 344,494 | 258,668 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,450,432 | 45,326 | 10,036,864 | 593,755 | 507,929 | 18,554.84 | 15,872.78 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 1,178,609 | 1,178,609 | 8,995,218 | 345,409 | 259,583 | 345,409 | 259,583 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,178,705 | 1,178,705 | 8,995,410 | 345,505 | 259,679 | 345,505 | 259,679 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 844,868 | 844,868 | 8,315,736 | 12,731 | 8,568 | 12,731 | 8,568 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 1,087,985 | 10,879.85 | 8,793,970 | 256,140 | 251,589 | 2,561.40 | 2,515.89 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,066,096 | 33,315.50 | 8,764,192 | 178,084 | 173,317 | 5,565.12 | 5,416.16 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 1,086,405 | 10,864.05 | 8,790,810 | 254,560 | 250,009 | 2,545.60 | 2,500.09 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 1,085,877 | 10,858.77 | 8,807,754 | 254,086 | 249,535 | 2,540.86 | 2,495.35 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 844,780 | 844,780 | 8,305,560 | 12,738 | 8,575 | 12,738 | 8,575 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 1,234,809 | 1,234,809 | 9,097,618 | 402,987 | 316,137 | 402,987 | 316,137 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,179,792 | 21,797.92 | 12,591,584 | 1,327,312 | 1,241,557 | 13,273.12 | 12,415.57 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 1,176,739 | 1,176,739 | 8,985,478 | 343,784 | 257,958 | 343,784 | 257,958 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 1,177,654 | 1,177,654 | 8,987,308 | 344,699 | 258,873 | 344,699 | 258,873 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,186,340 | 1,186,340 | 9,010,680 | 353,140 | 267,314 | 353,140 | 267,314 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 1,018,885 | 1,018,885 | 8,675,770 | 185,685 | 99,859 | 185,685 | 99,859 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 1,178,378 | 1,178,378 | 8,996,756 | 345,159 | 259,333 | 345,159 | 259,333 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 1,015,114 | 1,015,114 | 8,670,228 | 182,356 | 96,530 | 182,356 | 96,530 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 843,882 | 843,882 | 8,311,764 | 11,980 | 7,817 | 11,980 | 7,817 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 1,177,709 | 1,177,709 | 8,989,418 | 344,547 | 258,721 | 344,547 | 258,721 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 1,178,157 | 1,178,157 | 8,990,314 | 345,456 | 259,630 | 345,456 | 259,630 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 1,186,262 | 1,186,262 | 9,006,524 | 353,100 | 267,274 | 353,100 | 267,274 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 1,018,342 | 1,018,342 | 8,670,684 | 185,641 | 99,815 | 185,641 | 99,815 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,407,785 | 43,993.28 | 9,959,570 | 571,455 | 485,643 | 17,857.97 | 15,176.34 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,087,864 | 10,878.64 | 8,801,728 | 255,943 | 251,392 | 2,559.43 | 2,513.92 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 1,085,528 | 10,855.28 | 8,805,056 | 253,756 | 249,205 | 2,537.56 | 2,492.05 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 1,178,361 | 1,178,361 | 8,994,722 | 345,161 | 259,335 | 345,161 | 259,335 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 1,179,268 | 1,179,268 | 8,996,536 | 346,068 | 260,242 | 346,068 | 260,242 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 1,087,641 | 10,876.41 | 8,797,282 | 255,758 | 251,207 | 2,557.58 | 2,512.07 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,086,976 | 10,869.76 | 8,813,952 | 255,147 | 250,596 | 2,551.47 | 2,505.96 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 938,579 | 938,579 | 8,493,158 | 107,616 | 103,399 | 107,616 | 103,399 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 1,062,771 | 1,062,771 | 8,741,542 | 231,808 | 227,591 | 231,808 | 227,591 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 1,062,813 | 1,062,813 | 8,741,626 | 231,850 | 227,633 | 231,850 | 227,633 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 944,748 | 944,748 | 8,505,496 | 113,785 | 109,568 | 113,785 | 109,568 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 1,319,262 | 13,192.62 | 9,258,524 | 488,483 | 402,991 | 4,884.83 | 4,029.91 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,060,069 | 33,127.16 | 8,740,138 | 229,068 | 143,576 | 7,158.38 | 4,486.75 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 1,036,144 | 32,379.50 | 9,212,288 | 181,191 | 176,984 | 5,662.22 | 5,530.75 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 930,897 | 930,897 | 8,503,794 | 98,738 | 94,521 | 98,738 | 94,521 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 1,037,296 | 32,415.50 | 9,214,592 | 182,343 | 178,136 | 5,698.22 | 5,566.75 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 930,749 | 930,749 | 8,503,498 | 98,590 | 94,373 | 98,590 | 94,373 |
| hash-set | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 934,368 | 934,368 | 8,518,736 | 100,378 | 14,877 | 100,378 | 14,877 |
| hash-set | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 973,791 | 60,861.94 | 8,837,582 | 140,031 | 54,663 | 8,751.94 | 3,416.44 |
| hash-set | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,017,017 | 31,781.78 | 9,182,034 | 182,605 | 97,123 | 5,706.41 | 3,035.09 |
| hash-set | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 942,643 | 235,660.75 | 8,583,286 | 108,234 | 22,733 | 27,058.50 | 5,683.25 |
| hash-set | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,106,306 | 17,286.03 | 9,872,612 | 268,688 | 183,234 | 4,198.25 | 2,863.03 |
| hash-set | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,156,553 | 36,142.28 | 9,461,106 | 322,141 | 236,659 | 10,066.91 | 7,395.59 |
| hash-set | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 1,017,912 | 1,017,912 | 8,685,824 | 183,922 | 98,421 | 183,922 | 98,421 |
| hash-set | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 1,112,511 | 69,531.94 | 9,115,022 | 278,751 | 193,383 | 17,421.94 | 12,086.44 |
| hash-set | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 1,215,423 | 37,981.97 | 9,578,846 | 381,011 | 295,529 | 11,906.59 | 9,235.28 |
| hash-set | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 1,037,107 | 259,276.75 | 8,772,214 | 202,698 | 117,197 | 50,674.50 | 29,299.25 |
| hash-set | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 1,426,718 | 22,292.47 | 10,513,436 | 589,100 | 503,646 | 9,204.69 | 7,869.47 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,156,551 | 36,142.22 | 9,449,102 | 322,001 | 236,519 | 10,062.53 | 7,391.22 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 944,772 | 944,772 | 8,507,544 | 113,790 | 109,573 | 113,790 | 109,573 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 1,062,379 | 1,062,379 | 8,742,758 | 231,858 | 227,641 | 231,858 | 227,641 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 1,061,209 | 10,612.09 | 8,740,418 | 231,008 | 226,791 | 2,310.08 | 2,267.91 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 1,062,168 | 10,621.68 | 8,750,336 | 231,891 | 227,674 | 2,318.91 | 2,276.74 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 930,846 | 930,846 | 8,493,692 | 98,782 | 94,565 | 98,782 | 94,565 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 930,211 | 930,211 | 8,492,422 | 98,608 | 94,391 | 98,608 | 94,391 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 932,603 | 932,603 | 8,503,206 | 100,482 | 14,990 | 100,482 | 14,990 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,240,741 | 38,773.16 | 9,617,482 | 385,826 | 300,344 | 12,057.06 | 9,385.75 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 1,016,051 | 1,016,051 | 8,670,102 | 183,930 | 98,438 | 183,930 | 98,438 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,016,147 | 1,016,147 | 8,670,294 | 184,026 | 98,534 | 184,026 | 98,534 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 842,923 | 842,923 | 8,311,846 | 12,087 | 8,233 | 12,087 | 8,233 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 1,062,037 | 10,620.37 | 8,742,074 | 231,836 | 227,619 | 2,318.36 | 2,276.19 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,002,668 | 31,333.38 | 8,637,336 | 150,914 | 146,697 | 4,716.06 | 4,584.28 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 842,837 | 842,837 | 8,301,674 | 12,096 | 8,242 | 12,096 | 8,242 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 1,079,711 | 1,079,711 | 8,787,422 | 249,651 | 163,083 | 249,651 | 163,083 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,164,692 | 21,646.92 | 12,561,384 | 1,246,598 | 1,161,153 | 12,465.98 | 11,611.53 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,023,744 | 1,023,744 | 8,685,488 | 191,623 | 106,131 | 191,623 | 106,131 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 936,140 | 936,140 | 8,510,280 | 104,019 | 18,527 | 104,019 | 18,527 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 842,244 | 842,244 | 8,308,488 | 11,341 | 7,487 | 11,341 | 7,487 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 1,026,184 | 1,026,184 | 8,686,368 | 194,101 | 108,609 | 194,101 | 108,609 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 931,714 | 931,714 | 8,497,428 | 100,092 | 14,600 | 100,092 | 14,600 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,156,369 | 36,136.53 | 9,456,738 | 321,995 | 236,513 | 10,062.34 | 7,391.03 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 1,061,123 | 10,611.23 | 8,748,246 | 230,846 | 226,629 | 2,308.46 | 2,266.29 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 942,028 | 942,028 | 8,500,056 | 109,986 | 105,435 | 109,986 | 105,435 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 1,078,657 | 1,078,657 | 8,773,314 | 246,615 | 242,064 | 246,615 | 242,064 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 1,078,699 | 1,078,699 | 8,773,398 | 246,657 | 242,106 | 246,657 | 242,106 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 949,063 | 949,063 | 8,514,126 | 117,021 | 112,470 | 117,021 | 112,470 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 1,311,445 | 13,114.45 | 9,242,890 | 479,365 | 393,539 | 4,793.65 | 3,935.39 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,223,032 | 38,219.75 | 9,066,064 | 390,952 | 305,126 | 12,217.25 | 9,535.19 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 1,090,816 | 34,088 | 9,321,632 | 234,101 | 229,550 | 7,315.66 | 7,173.44 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 933,437 | 933,437 | 8,508,874 | 100,199 | 95,648 | 100,199 | 95,648 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 1,091,968 | 34,124 | 9,323,936 | 235,253 | 230,702 | 7,351.66 | 7,209.44 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 933,289 | 933,289 | 8,508,578 | 100,051 | 95,500 | 100,051 | 95,500 |
| hash-set | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,015,136 | 1,015,136 | 8,680,272 | 182,054 | 96,228 | 182,054 | 96,228 |
| hash-set | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,082,039 | 67,627.44 | 9,054,078 | 246,956 | 161,130 | 15,434.75 | 10,070.62 |
| hash-set | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,152,593 | 36,018.53 | 9,453,186 | 316,225 | 230,413 | 9,882.03 | 7,200.41 |
| hash-set | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,028,461 | 257,115.25 | 8,754,922 | 194,902 | 109,076 | 48,725.50 | 27,269 |
| hash-set | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,293,750 | 20,214.84 | 10,247,500 | 455,411 | 369,610 | 7,115.80 | 5,775.16 |
| hash-set | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,361,793 | 42,556.03 | 9,871,586 | 525,425 | 439,613 | 16,419.53 | 13,737.91 |
| hash-set | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 1,178,034 | 1,178,034 | 9,006,068 | 344,952 | 259,126 | 344,952 | 259,126 |
| hash-set | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 1,290,423 | 80,651.44 | 9,470,846 | 455,340 | 369,514 | 28,458.75 | 23,094.62 |
| hash-set | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 1,410,753 | 44,086.03 | 9,969,506 | 574,385 | 488,573 | 17,949.53 | 15,267.91 |
| hash-set | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 1,200,341 | 300,085.25 | 9,098,682 | 366,782 | 280,956 | 91,695.50 | 70,239 |
| hash-set | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 1,653,670 | 25,838.59 | 10,967,340 | 815,331 | 729,530 | 12,739.55 | 11,398.91 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,360,793 | 42,524.78 | 9,857,586 | 525,066 | 439,240 | 16,408.31 | 13,726.25 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 949,087 | 949,087 | 8,516,174 | 117,026 | 112,475 | 117,026 | 112,475 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 1,078,265 | 1,078,265 | 8,774,530 | 246,665 | 242,114 | 246,665 | 242,114 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 1,077,673 | 10,776.73 | 8,773,346 | 245,828 | 241,277 | 2,458.28 | 2,412.77 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 1,078,632 | 10,786.32 | 8,783,264 | 246,711 | 242,160 | 2,467.11 | 2,421.60 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 933,386 | 933,386 | 8,498,772 | 100,243 | 95,692 | 100,243 | 95,692 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 932,751 | 932,751 | 8,497,502 | 100,069 | 95,518 | 100,069 | 95,518 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,015,325 | 1,015,325 | 8,668,650 | 182,125 | 96,299 | 182,125 | 96,299 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,434,512 | 44,828.50 | 10,005,024 | 577,835 | 492,009 | 18,057.34 | 15,375.28 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 1,178,127 | 1,178,127 | 8,994,254 | 344,927 | 259,101 | 344,927 | 259,101 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,178,223 | 1,178,223 | 8,994,446 | 345,023 | 259,197 | 345,023 | 259,197 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 844,870 | 844,870 | 8,315,740 | 12,733 | 8,570 | 12,733 | 8,570 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 1,078,501 | 10,785.01 | 8,775,002 | 246,656 | 242,105 | 2,466.56 | 2,421.05 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,011,694 | 31,615.44 | 8,655,388 | 159,012 | 154,331 | 4,969.12 | 4,822.84 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 844,784 | 844,784 | 8,305,568 | 12,742 | 8,579 | 12,742 | 8,579 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 1,234,833 | 1,234,833 | 9,097,666 | 403,011 | 316,161 | 403,011 | 316,161 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,206,923 | 22,069.23 | 12,645,846 | 1,288,320 | 1,202,542 | 12,883.20 | 12,025.42 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,186,317 | 1,186,317 | 9,010,634 | 353,117 | 267,291 | 353,117 | 267,291 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 1,018,858 | 1,018,858 | 8,675,716 | 185,658 | 99,832 | 185,658 | 99,832 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 843,902 | 843,902 | 8,311,804 | 12,000 | 7,837 | 12,000 | 7,837 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 1,190,424 | 1,190,424 | 9,014,848 | 357,262 | 271,436 | 357,262 | 271,436 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 1,014,436 | 1,014,436 | 8,662,872 | 181,735 | 95,909 | 181,735 | 95,909 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,361,609 | 42,550.28 | 9,867,218 | 525,279 | 439,467 | 16,414.97 | 13,733.34 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 1,077,587 | 10,775.87 | 8,781,174 | 245,666 | 241,115 | 2,456.66 | 2,411.15 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 846,124 | 846,124 | 8,318,248 | 12,117 | 8,263 | 12,117 | 8,263 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,024,055 | 32,001.72 | 9,178,110 | 169,668 | 165,814 | 5,302.12 | 5,181.69 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 928,617 | 928,617 | 8,489,234 | 93,994 | 90,140 | 93,994 | 90,140 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 846,446 | 846,446 | 8,324,892 | 12,284 | 8,430 | 12,284 | 8,430 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 846,072 | 846,072 | 8,318,144 | 12,065 | 8,211 | 12,065 | 8,211 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 941,753 | 18,465.75 | 8,525,506 | 107,035 | 103,181 | 2,098.73 | 2,023.16 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 951,629 | 9,516.29 | 8,545,258 | 116,911 | 113,057 | 1,169.11 | 1,130.57 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 941,746 | 18,465.61 | 8,525,492 | 107,028 | 103,174 | 2,098.59 | 2,023.02 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 951,622 | 9,516.22 | 8,545,244 | 116,904 | 113,050 | 1,169.04 | 1,130.50 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 940,472 | 18,440.63 | 8,524,944 | 107,059 | 103,205 | 2,099.20 | 2,023.63 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 949,887 | 9,498.87 | 8,543,774 | 116,935 | 113,081 | 1,169.35 | 1,130.81 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 925,274 | 925,274 | 8,478,548 | 92,991 | 89,137 | 92,991 | 89,137 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 934,214 | 29,194.19 | 8,496,428 | 101,931 | 98,077 | 3,185.34 | 3,064.91 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 947,408 | 9,474.08 | 8,512,816 | 115,220 | 111,366 | 1,152.20 | 1,113.66 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 933,622 | 29,175.69 | 8,485,244 | 101,434 | 97,580 | 3,169.81 | 3,049.38 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 953,263 | 29,789.47 | 8,544,526 | 99,011 | 95,157 | 3,094.09 | 2,973.66 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 928,007 | 928,007 | 8,494,014 | 93,858 | 90,004 | 93,858 | 90,004 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 927,801 | 927,801 | 8,493,602 | 93,684 | 89,830 | 93,684 | 89,830 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 948,945 | 9,489.45 | 8,525,890 | 114,891 | 111,037 | 1,148.91 | 1,110.37 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 933,649 | 29,176.53 | 8,503,298 | 101,290 | 97,436 | 3,165.31 | 3,044.88 |
| history-ring | retained | 100 | len | 1 / call | 1 | 845,984 | 845,984 | 8,307,968 | 12,072 | 8,218 | 12,072 | 8,218 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 846,194 | 846,194 | 8,328,388 | 12,064 | 8,210 | 12,064 | 8,210 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 846,241 | 846,241 | 8,332,482 | 12,073 | 8,219 | 12,073 | 8,219 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 1,606,998 | 16,069.98 | 11,445,996 | 686,726 | 601,620 | 6,867.26 | 6,016.20 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 1,209,956 | 37,811.12 | 9,551,912 | 355,550 | 270,278 | 11,110.94 | 8,446.19 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 1,013,159 | 1,013,159 | 8,660,318 | 178,517 | 93,245 | 178,517 | 93,245 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 925,757 | 925,757 | 8,479,514 | 93,474 | 89,620 | 93,474 | 89,620 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 953,050 | 29,782.81 | 8,534,100 | 99,333 | 95,479 | 3,104.16 | 2,983.72 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 933,949 | 116,743.62 | 8,495,898 | 95,988 | 92,134 | 11,998.50 | 11,516.75 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 844,564 | 844,564 | 8,315,128 | 12,692 | 8,520 | 12,692 | 8,520 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,023,797 | 31,993.66 | 9,177,594 | 168,081 | 163,931 | 5,252.53 | 5,122.84 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 926,758 | 926,758 | 8,485,516 | 94,491 | 90,319 | 94,491 | 90,319 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 844,665 | 844,665 | 8,321,330 | 12,859 | 8,687 | 12,859 | 8,687 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 844,512 | 844,512 | 8,315,024 | 12,640 | 8,468 | 12,640 | 8,468 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 939,444 | 18,420.47 | 8,520,888 | 107,082 | 102,910 | 2,099.65 | 2,017.84 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 949,144 | 9,491.44 | 8,540,288 | 116,782 | 112,610 | 1,167.82 | 1,126.10 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 939,437 | 18,420.33 | 8,520,874 | 107,075 | 102,903 | 2,099.51 | 2,017.71 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 949,137 | 9,491.37 | 8,540,274 | 116,775 | 112,603 | 1,167.75 | 1,126.03 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 941,700 | 18,464.71 | 8,527,400 | 107,084 | 102,921 | 2,099.69 | 2,018.06 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 950,939 | 9,509.39 | 8,545,878 | 116,784 | 112,621 | 1,167.84 | 1,126.21 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 924,789 | 924,789 | 8,477,578 | 93,478 | 89,306 | 93,478 | 89,306 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 933,377 | 29,168.03 | 8,494,754 | 102,066 | 97,894 | 3,189.56 | 3,059.19 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 946,311 | 9,463.11 | 8,510,622 | 115,091 | 110,919 | 1,150.91 | 1,109.19 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 932,877 | 29,152.41 | 8,483,754 | 101,657 | 97,485 | 3,176.78 | 3,046.41 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 954,626 | 29,832.06 | 8,547,252 | 100,575 | 96,403 | 3,142.97 | 3,012.59 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 926,267 | 926,267 | 8,490,534 | 94,257 | 90,085 | 94,257 | 90,085 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 927,215 | 927,215 | 8,492,430 | 93,959 | 89,787 | 93,959 | 89,787 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 946,677 | 9,466.77 | 8,521,354 | 114,762 | 110,590 | 1,147.62 | 1,105.90 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 932,812 | 29,150.38 | 8,501,624 | 101,425 | 97,253 | 3,169.53 | 3,039.16 |
| history-ring | stable | 100 | len | 1 / call | 1 | 844,424 | 844,424 | 8,304,848 | 12,647 | 8,475 | 12,647 | 8,475 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 844,630 | 844,630 | 8,325,260 | 12,639 | 8,467 | 12,639 | 8,467 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 844,677 | 844,677 | 8,329,354 | 12,648 | 8,476 | 12,648 | 8,476 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 1,703,306 | 17,033.06 | 11,638,612 | 783,571 | 698,129 | 7,835.71 | 6,981.29 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 1,350,605 | 42,206.41 | 9,833,210 | 494,870 | 409,302 | 15,464.69 | 12,790.69 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 1,171,034 | 1,171,034 | 8,976,068 | 338,748 | 253,158 | 338,748 | 253,158 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 925,272 | 925,272 | 8,478,544 | 93,961 | 89,789 | 93,961 | 89,789 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 954,413 | 29,825.41 | 8,536,826 | 100,897 | 96,725 | 3,153.03 | 3,022.66 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 932,651 | 116,581.38 | 8,493,302 | 96,506 | 92,457 | 12,063.25 | 11,557.12 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 934,337 | 934,337 | 8,484,674 | 114,303 | 110,086 | 114,303 | 110,086 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 1,008,879 | 10,088.79 | 8,633,758 | 188,845 | 184,628 | 1,888.45 | 1,846.28 |
| map | retained | 100 | any_first | 1 / entries | 1 | 934,366 | 934,366 | 8,484,732 | 114,332 | 110,115 | 114,332 | 110,115 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 1,009,800 | 10,098 | 8,635,600 | 189,766 | 185,549 | 1,897.66 | 1,855.49 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,138,109 | 21,381.09 | 10,896,218 | 1,317,989 | 1,232,497 | 13,179.89 | 12,324.97 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 1,483,620 | 46,363.12 | 9,587,240 | 663,548 | 578,056 | 20,735.88 | 18,064.25 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 958,645 | 38,345.80 | 8,541,290 | 139,740 | 135,523 | 5,589.60 | 5,420.92 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 918,308 | 918,308 | 8,486,616 | 99,626 | 95,409 | 99,626 | 95,409 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 918,204 | 918,204 | 8,486,408 | 99,522 | 95,305 | 99,522 | 95,305 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,393,204 | 23,932.04 | 11,408,408 | 1,575,110 | 1,488,171 | 15,751.10 | 14,881.71 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,411,807 | 34,118.07 | 13,451,614 | 2,595,714 | 2,510,222 | 25,957.14 | 25,102.22 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 943,159 | 37,726.36 | 8,518,318 | 124,182 | 119,965 | 4,967.28 | 4,798.60 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 952,646 | 38,105.84 | 8,541,292 | 133,631 | 129,414 | 5,345.24 | 5,176.56 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 1,005,366 | 1,005,366 | 8,644,732 | 184,823 | 99,331 | 184,823 | 99,331 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 921,426 | 921,426 | 8,476,852 | 101,344 | 15,852 | 101,344 | 15,852 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,421,983 | 44,436.97 | 9,979,966 | 597,759 | 512,246 | 18,679.97 | 16,007.69 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,454,694 | 45,459.19 | 10,045,388 | 630,470 | 544,957 | 19,702.19 | 17,029.91 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,696,166 | 53,005.19 | 10,528,332 | 871,942 | 786,429 | 27,248.19 | 24,575.91 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,396,765 | 23,967.65 | 11,423,530 | 1,578,599 | 1,491,660 | 15,785.99 | 14,916.60 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,330,832 | 23,308.32 | 11,301,664 | 1,514,625 | 1,429,133 | 15,146.25 | 14,291.33 |
| map | retained | 100 | find_first | 1 / entries | 1 | 934,981 | 934,981 | 8,487,962 | 114,322 | 110,105 | 114,322 | 110,105 |
| map | retained | 100 | find_last | 100 / entries | 1 | 1,010,161 | 10,101.61 | 8,638,322 | 189,502 | 185,285 | 1,895.02 | 1,852.85 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 970,062 | 19,020.82 | 8,558,124 | 149,403 | 145,186 | 2,929.47 | 2,846.78 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 1,009,386 | 10,093.86 | 8,636,772 | 189,649 | 185,432 | 1,896.49 | 1,854.32 |
| map | retained | 100 | first | 1 / calls | 1 | 935,481 | 935,481 | 8,490,962 | 114,803 | 110,586 | 114,803 | 110,586 |
| map | retained | 100 | fold | 100 / entries | 1 | 1,016,512 | 10,165.12 | 8,651,024 | 197,664 | 193,447 | 1,976.64 | 1,934.47 |
| map | retained | 100 | for_each | 100 / entries | 1 | 1,008,748 | 10,087.48 | 8,643,496 | 189,824 | 185,607 | 1,898.24 | 1,856.07 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 3,310,171 | 33,101.71 | 13,248,342 | 2,490,854 | 2,403,898 | 24,908.54 | 24,038.98 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 1,069,954 | 33,436.06 | 9,269,908 | 225,036 | 220,819 | 7,032.38 | 6,900.59 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 920,485 | 920,485 | 8,472,970 | 99,961 | 95,744 | 99,961 | 95,744 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 919,252 | 919,252 | 8,490,504 | 99,945 | 95,728 | 99,945 | 95,728 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 917,835 | 917,835 | 8,487,670 | 99,450 | 95,233 | 99,450 | 95,233 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 919,521 | 919,521 | 8,471,042 | 99,458 | 95,241 | 99,458 | 95,241 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 1,011,441 | 1,011,441 | 8,660,882 | 190,860 | 105,368 | 190,860 | 105,368 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 1,013,287 | 1,013,287 | 8,664,574 | 192,706 | 107,214 | 192,706 | 107,214 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 832,324 | 832,324 | 8,290,648 | 12,147 | 8,293 | 12,147 | 8,293 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 952,737 | 38,109.48 | 8,533,474 | 133,798 | 129,581 | 5,351.92 | 5,183.24 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 1,010,430 | 10,104.30 | 8,638,860 | 191,582 | 187,365 | 1,915.82 | 1,873.65 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 953,166 | 29,786.44 | 8,524,332 | 134,318 | 130,101 | 4,197.44 | 4,065.66 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 959,268 | 29,977.12 | 8,554,536 | 140,253 | 136,036 | 4,382.91 | 4,251.12 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 1,020,337 | 10,203.37 | 8,666,674 | 201,413 | 197,196 | 2,014.13 | 1,971.96 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 963,351 | 30,104.72 | 8,552,702 | 144,427 | 140,210 | 4,513.34 | 4,381.56 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 977,716 | 9,777.16 | 8,573,432 | 158,868 | 154,651 | 1,588.68 | 1,546.51 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 941,308 | 29,415.88 | 8,500,616 | 122,460 | 118,243 | 3,826.88 | 3,695.09 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 949,577 | 37,983.08 | 8,553,154 | 131,300 | 127,083 | 5,252 | 5,083.32 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 943,584 | 37,743.36 | 8,533,168 | 125,383 | 121,166 | 5,015.32 | 4,846.64 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 985,772 | 9,857.72 | 8,597,544 | 166,848 | 162,631 | 1,668.48 | 1,626.31 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 949,724 | 29,678.88 | 8,525,448 | 130,800 | 126,583 | 4,087.50 | 3,955.72 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 944,226 | 37,769.04 | 8,524,452 | 125,211 | 120,994 | 5,008.44 | 4,839.76 |
| map | retained | 100 | last | 1 / calls | 1 | 937,613 | 937,613 | 8,493,226 | 116,954 | 112,737 | 116,954 | 112,737 |
| map | retained | 100 | len | 1 / calls | 1 | 832,227 | 832,227 | 8,280,454 | 12,145 | 8,291 | 12,145 | 8,291 |
| map | retained | 100 | new | 1 / calls | 1 | 1,068,135 | 1,068,135 | 8,768,270 | 248,780 | 162,212 | 248,780 | 162,212 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 1,041,031 | 1,041,031 | 8,710,062 | 220,253 | 134,761 | 220,253 | 134,761 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 1,033,883 | 1,033,883 | 8,693,766 | 213,148 | 127,656 | 213,148 | 127,656 |
| map | retained | 100 | populate | 100 / entry | 1 | 3,127,781 | 31,277.81 | 14,329,562 | 2,481,019 | 2,395,872 | 24,810.19 | 23,958.72 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 1,009,465 | 1,009,465 | 8,650,930 | 190,170 | 104,678 | 190,170 | 104,678 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 1,011,311 | 1,011,311 | 8,654,622 | 192,016 | 106,524 | 192,016 | 106,524 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 963,992 | 38,559.68 | 8,571,984 | 145,810 | 141,593 | 5,832.40 | 5,663.72 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 958,601 | 38,344.04 | 8,553,202 | 139,268 | 135,051 | 5,570.72 | 5,402.04 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 949,778 | 37,991.12 | 8,551,556 | 131,520 | 127,303 | 5,260.80 | 5,092.12 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 943,324 | 37,732.96 | 8,530,648 | 125,142 | 120,925 | 5,005.68 | 4,837 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 962,866 | 38,514.64 | 8,577,732 | 144,608 | 140,391 | 5,784.32 | 5,615.64 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 956,379 | 38,255.16 | 8,556,758 | 138,197 | 133,980 | 5,527.88 | 5,359.20 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 1,116,670 | 1,116,670 | 8,871,340 | 296,089 | 210,597 | 296,089 | 210,597 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 936,953 | 936,953 | 8,511,906 | 116,372 | 30,880 | 116,372 | 30,880 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 1,006,233 | 1,006,233 | 8,652,466 | 185,633 | 100,141 | 185,633 | 100,141 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 921,414 | 921,414 | 8,482,828 | 101,275 | 15,783 | 101,275 | 15,783 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,110,944 | 51,109.44 | 16,843,888 | 4,288,995 | 4,203,503 | 42,889.95 | 42,035.03 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 1,811,085 | 56,596.41 | 10,244,170 | 989,136 | 903,644 | 30,910.50 | 28,238.88 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 946,197 | 29,568.66 | 8,540,394 | 128,174 | 123,957 | 4,005.44 | 3,873.66 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 958,300 | 29,946.88 | 8,568,600 | 140,239 | 136,022 | 4,382.47 | 4,250.69 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 945,749 | 29,554.66 | 8,543,498 | 127,688 | 123,471 | 3,990.25 | 3,858.47 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 945,720 | 29,553.75 | 8,541,440 | 127,678 | 123,461 | 3,989.94 | 3,858.16 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 958,203 | 29,943.84 | 8,558,406 | 139,131 | 134,914 | 4,347.84 | 4,216.06 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 957,307 | 29,915.84 | 8,570,614 | 139,208 | 134,991 | 4,350.25 | 4,218.47 |
| map | retained | 100 | storage | 1 / calls | 1 | 831,333 | 831,333 | 8,286,666 | 11,385 | 7,531 | 11,385 | 7,531 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 1,011,839 | 1,011,839 | 8,657,678 | 191,296 | 105,804 | 191,296 | 105,804 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 1,012,839 | 1,012,839 | 8,659,678 | 192,757 | 107,265 | 192,757 | 107,265 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 1,115,837 | 1,115,837 | 8,877,674 | 296,587 | 211,095 | 296,587 | 211,095 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 934,803 | 934,803 | 8,515,606 | 116,475 | 30,983 | 116,475 | 30,983 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 1,117,043 | 1,117,043 | 8,868,086 | 296,500 | 211,008 | 296,500 | 211,008 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 936,453 | 936,453 | 8,506,906 | 116,371 | 30,879 | 116,371 | 30,879 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,695,224 | 52,975.75 | 10,534,448 | 872,402 | 786,889 | 27,262.56 | 24,590.28 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 1,108,654 | 11,086.54 | 8,843,308 | 289,730 | 285,513 | 2,897.30 | 2,855.13 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 984,886 | 30,777.69 | 8,595,772 | 165,962 | 161,745 | 5,186.31 | 5,054.53 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 942,699 | 37,707.96 | 8,519,398 | 123,703 | 119,486 | 4,948.12 | 4,779.44 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 952,221 | 38,088.84 | 8,530,442 | 133,297 | 129,080 | 5,331.88 | 5,163.20 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 1,006,250 | 1,006,250 | 8,650,500 | 185,669 | 100,177 | 185,669 | 100,177 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 1,017,106 | 1,017,106 | 8,672,212 | 196,525 | 111,033 | 196,525 | 111,033 |
| map | retained | 100 | values_full | 100 / entries | 1 | 1,009,534 | 10,095.34 | 8,641,068 | 190,648 | 186,431 | 1,906.48 | 1,864.31 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 952,610 | 29,769.06 | 8,527,220 | 133,724 | 129,507 | 4,178.88 | 4,047.09 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 952,211 | 38,088.44 | 8,544,422 | 133,158 | 128,941 | 5,326.32 | 5,157.64 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 941,030 | 941,030 | 8,498,060 | 120,697 | 116,167 | 120,697 | 116,167 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 1,019,149 | 10,191.49 | 8,654,298 | 198,816 | 194,286 | 1,988.16 | 1,942.86 |
| map | stable | 100 | any_first | 1 / entries | 1 | 941,059 | 941,059 | 8,498,118 | 120,726 | 116,196 | 120,726 | 116,196 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 1,020,070 | 10,200.70 | 8,656,140 | 199,737 | 195,207 | 1,997.37 | 1,952.07 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,295,068 | 22,950.68 | 11,210,136 | 1,474,697 | 1,388,892 | 14,746.97 | 13,888.92 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 1,656,597 | 51,768.66 | 9,933,194 | 836,226 | 750,421 | 26,132.06 | 23,450.66 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 966,945 | 38,677.80 | 8,557,890 | 147,843 | 143,313 | 5,913.72 | 5,732.52 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 847,696 | 847,696 | 8,345,392 | 26,457 | 21,931 | 26,457 | 21,931 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 847,592 | 847,592 | 8,345,184 | 26,353 | 21,827 | 26,353 | 21,827 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,347,162 | 23,471.62 | 11,316,324 | 1,528,745 | 1,441,493 | 15,287.45 | 14,414.93 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,669,330 | 36,693.30 | 13,966,660 | 2,853,400 | 2,767,585 | 28,534 | 27,675.85 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 950,619 | 38,024.76 | 8,533,238 | 131,672 | 127,142 | 5,266.88 | 5,085.68 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 959,930 | 38,397.20 | 8,555,860 | 140,945 | 136,415 | 5,637.80 | 5,456.60 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 1,172,701 | 1,172,701 | 8,979,402 | 351,248 | 265,443 | 351,248 | 265,443 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 929,228 | 929,228 | 8,492,456 | 108,236 | 22,431 | 108,236 | 22,431 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,703,721 | 53,241.28 | 10,543,442 | 877,451 | 791,760 | 27,420.34 | 24,742.50 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,739,188 | 54,349.62 | 10,614,376 | 912,918 | 827,227 | 28,528.69 | 25,850.84 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,973,277 | 61,664.91 | 11,082,554 | 1,147,007 | 1,061,316 | 35,843.97 | 33,166.12 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,466,035 | 24,660.35 | 11,562,070 | 1,647,557 | 1,560,305 | 16,475.57 | 15,603.05 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,393,521 | 23,935.21 | 11,427,042 | 1,577,477 | 1,491,662 | 15,774.77 | 14,916.62 |
| map | stable | 100 | find_first | 1 / entries | 1 | 941,674 | 941,674 | 8,501,348 | 120,716 | 116,186 | 120,716 | 116,186 |
| map | stable | 100 | find_last | 100 / entries | 1 | 1,020,431 | 10,204.31 | 8,658,862 | 199,473 | 194,943 | 1,994.73 | 1,949.43 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 978,135 | 19,179.12 | 8,574,270 | 157,177 | 152,647 | 3,081.90 | 2,993.08 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 1,019,656 | 10,196.56 | 8,657,312 | 199,620 | 195,090 | 1,996.20 | 1,950.90 |
| map | stable | 100 | first | 1 / calls | 1 | 942,174 | 942,174 | 8,504,348 | 121,197 | 116,667 | 121,197 | 116,667 |
| map | stable | 100 | fold | 100 / entries | 1 | 1,026,689 | 10,266.89 | 8,671,378 | 207,644 | 203,114 | 2,076.44 | 2,031.14 |
| map | stable | 100 | for_each | 100 / entries | 1 | 1,018,925 | 10,189.25 | 8,663,850 | 199,804 | 195,274 | 1,998.04 | 1,952.74 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 3,511,601 | 35,116.01 | 13,651,202 | 2,693,268 | 2,606,016 | 26,932.68 | 26,060.16 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 1,209,315 | 37,791.09 | 9,548,630 | 364,225 | 359,809 | 11,382.03 | 11,244.03 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 928,203 | 928,203 | 8,488,406 | 106,769 | 102,239 | 106,769 | 102,239 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 928,738 | 928,738 | 8,509,476 | 106,874 | 102,348 | 106,874 | 102,348 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 847,223 | 847,223 | 8,346,446 | 26,281 | 21,755 | 26,281 | 21,755 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 847,141 | 847,141 | 8,326,282 | 26,168 | 21,638 | 26,168 | 21,638 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 1,178,574 | 1,178,574 | 8,995,148 | 357,083 | 271,278 | 357,083 | 271,278 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 1,180,633 | 1,180,633 | 8,999,266 | 359,142 | 273,337 | 359,142 | 273,337 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 833,238 | 833,238 | 8,292,476 | 12,810 | 8,647 | 12,810 | 8,647 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 960,021 | 38,400.84 | 8,548,042 | 141,112 | 136,582 | 5,644.48 | 5,463.28 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 1,020,607 | 10,206.07 | 8,659,214 | 201,562 | 197,032 | 2,015.62 | 1,970.32 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 960,456 | 30,014.25 | 8,538,912 | 141,411 | 136,881 | 4,419.09 | 4,277.53 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 966,816 | 30,213 | 8,569,632 | 147,831 | 143,301 | 4,619.72 | 4,478.16 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 1,030,198 | 10,301.98 | 8,686,396 | 211,077 | 206,547 | 2,110.77 | 2,065.47 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 971,142 | 30,348.19 | 8,568,284 | 152,021 | 147,491 | 4,750.66 | 4,609.09 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 987,741 | 9,877.41 | 8,593,482 | 168,696 | 164,166 | 1,686.96 | 1,641.66 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 948,999 | 29,656.22 | 8,515,998 | 129,954 | 125,424 | 4,061.06 | 3,919.50 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 959,928 | 38,397.12 | 8,573,856 | 137,068 | 132,542 | 5,482.72 | 5,301.68 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 955,292 | 38,211.68 | 8,556,584 | 132,508 | 127,982 | 5,300.32 | 5,119.28 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 996,091 | 9,960.91 | 8,618,182 | 176,970 | 172,440 | 1,769.70 | 1,724.40 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 957,709 | 29,928.41 | 8,541,418 | 138,588 | 134,058 | 4,330.88 | 4,189.31 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 951,686 | 38,067.44 | 8,539,372 | 132,701 | 128,171 | 5,308.04 | 5,126.84 |
| map | stable | 100 | last | 1 / calls | 1 | 864,706 | 864,706 | 8,347,412 | 43,748 | 39,218 | 43,748 | 39,218 |
| map | stable | 100 | len | 1 / calls | 1 | 833,141 | 833,141 | 8,282,282 | 12,808 | 8,645 | 12,808 | 8,645 |
| map | stable | 100 | new | 1 / calls | 1 | 1,219,492 | 1,219,492 | 9,070,984 | 401,121 | 314,260 | 401,121 | 314,260 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 1,207,741 | 1,207,741 | 9,043,482 | 386,919 | 301,114 | 386,919 | 301,114 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 1,200,847 | 1,200,847 | 9,027,694 | 379,813 | 294,008 | 379,813 | 294,008 |
| map | stable | 100 | populate | 100 / entry | 1 | 3,343,293 | 33,432.93 | 14,760,586 | 2,697,019 | 2,611,521 | 26,970.19 | 26,115.21 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 1,176,539 | 1,176,539 | 8,985,078 | 356,384 | 270,579 | 356,384 | 270,579 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 1,178,598 | 1,178,598 | 8,989,196 | 358,443 | 272,638 | 358,443 | 272,638 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 976,793 | 39,071.72 | 8,597,586 | 154,028 | 149,502 | 6,161.12 | 5,980.08 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 969,180 | 38,767.20 | 8,574,360 | 148,987 | 144,457 | 5,959.48 | 5,778.28 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 960,523 | 38,420.92 | 8,573,046 | 137,682 | 133,156 | 5,507.28 | 5,326.24 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 955,004 | 38,200.16 | 8,554,008 | 132,239 | 127,713 | 5,289.56 | 5,108.52 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 976,089 | 39,043.56 | 8,604,178 | 153,248 | 148,722 | 6,129.92 | 5,948.88 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 970,309 | 38,812.36 | 8,584,618 | 147,544 | 143,018 | 5,901.76 | 5,720.72 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 1,287,913 | 1,287,913 | 9,213,826 | 466,422 | 380,617 | 466,422 | 380,617 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 944,755 | 944,755 | 8,527,510 | 123,264 | 37,459 | 123,264 | 37,459 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 1,173,262 | 1,173,262 | 8,986,524 | 351,752 | 265,947 | 351,752 | 265,947 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 929,216 | 929,216 | 8,498,432 | 108,167 | 22,362 | 108,167 | 22,362 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,577,164 | 55,771.64 | 17,776,328 | 4,757,353 | 4,671,548 | 47,573.53 | 46,715.48 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 2,034,858 | 63,589.31 | 10,691,716 | 1,215,047 | 1,129,242 | 37,970.22 | 35,288.81 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 954,737 | 29,835.53 | 8,557,474 | 135,458 | 130,928 | 4,233.06 | 4,091.50 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 966,695 | 30,209.22 | 8,585,390 | 147,378 | 142,848 | 4,605.56 | 4,464 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 954,289 | 29,821.53 | 8,560,578 | 134,972 | 130,442 | 4,217.88 | 4,076.31 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 954,260 | 29,820.62 | 8,558,520 | 134,962 | 130,432 | 4,217.56 | 4,076 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 965,751 | 30,179.72 | 8,573,502 | 146,709 | 142,179 | 4,584.66 | 4,443.09 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 965,702 | 30,178.19 | 8,587,404 | 146,347 | 141,817 | 4,573.34 | 4,431.78 |
| map | stable | 100 | storage | 1 / calls | 1 | 831,146 | 831,146 | 8,286,292 | 12,044 | 7,881 | 12,044 | 7,881 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 1,179,070 | 1,179,070 | 8,992,140 | 357,617 | 271,812 | 357,617 | 271,812 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 1,180,185 | 1,180,185 | 8,994,370 | 359,193 | 273,388 | 359,193 | 273,388 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 1,289,036 | 1,289,036 | 9,224,072 | 467,229 | 381,424 | 467,229 | 381,424 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 944,621 | 944,621 | 8,535,242 | 123,736 | 37,931 | 123,736 | 37,931 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 1,288,384 | 1,288,384 | 9,210,768 | 466,931 | 381,126 | 466,931 | 381,126 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 944,255 | 944,255 | 8,522,510 | 123,263 | 37,458 | 123,263 | 37,458 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,973,523 | 61,672.59 | 11,091,046 | 1,147,214 | 1,061,523 | 35,850.44 | 33,172.59 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 1,118,831 | 11,188.31 | 8,863,662 | 299,710 | 295,180 | 2,997.10 | 2,951.80 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 992,176 | 31,005.50 | 8,610,352 | 173,055 | 168,525 | 5,407.97 | 5,266.41 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 950,159 | 38,006.36 | 8,534,318 | 131,193 | 126,663 | 5,247.72 | 5,066.52 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 959,736 | 38,389.44 | 8,545,472 | 140,615 | 136,085 | 5,624.60 | 5,443.40 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 1,173,279 | 1,173,279 | 8,984,558 | 351,788 | 265,983 | 351,788 | 265,983 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 1,188,422 | 1,188,422 | 9,014,844 | 366,931 | 281,126 | 366,931 | 281,126 |
| map | stable | 100 | values_full | 100 / entries | 1 | 1,019,711 | 10,197.11 | 8,661,422 | 200,628 | 196,098 | 2,006.28 | 1,960.98 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 959,900 | 29,996.88 | 8,541,800 | 140,817 | 136,287 | 4,400.53 | 4,258.97 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 959,495 | 38,379.80 | 8,558,990 | 140,472 | 135,942 | 5,618.88 | 5,437.68 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 1,257,682 | 39,302.56 | 11,767,364 | 215,367 | 211,274 | 6,730.22 | 6,602.31 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 943,510 | 943,510 | 8,595,020 | 96,955 | 92,748 | 96,955 | 92,748 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 939,882 | 939,882 | 8,587,764 | 99,884 | 95,412 | 99,884 | 95,412 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,445,078 | 45,158.69 | 12,646,156 | 399,711 | 314,260 | 12,490.97 | 9,820.62 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 1,025,144 | 1,025,144 | 8,766,288 | 184,756 | 98,947 | 184,756 | 98,947 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 1,273,064 | 39,783.25 | 11,788,128 | 230,844 | 226,751 | 7,213.88 | 7,085.97 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 943,063 | 943,063 | 8,584,126 | 97,060 | 92,853 | 97,060 | 92,853 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 940,291 | 940,291 | 8,578,582 | 100,388 | 95,916 | 100,388 | 95,916 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 1,074,179 | 10,741.79 | 8,764,358 | 240,811 | 236,339 | 2,408.11 | 2,363.39 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 1,072,957 | 10,729.57 | 8,779,914 | 239,422 | 234,950 | 2,394.22 | 2,349.50 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,942,488 | 60,702.75 | 11,020,976 | 993,310 | 907,534 | 31,040.94 | 28,360.44 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 1,036,469 | 1,036,469 | 8,710,938 | 199,926 | 113,878 | 199,926 | 113,878 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 845,934 | 845,934 | 8,317,868 | 12,573 | 8,454 | 12,573 | 8,454 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 952,206 | 952,206 | 8,614,412 | 112,193 | 107,721 | 112,193 | 107,721 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 983,559 | 30,736.22 | 8,677,118 | 143,546 | 139,074 | 4,485.81 | 4,346.06 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 1,022,302 | 10,223.02 | 8,662,604 | 188,915 | 184,443 | 1,889.15 | 1,844.43 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 1,074,335 | 10,743.35 | 8,774,670 | 240,872 | 236,400 | 2,408.72 | 2,364 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 1,021,118 | 10,211.18 | 8,678,236 | 187,564 | 183,092 | 1,875.64 | 1,830.92 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 1,073,007 | 10,730.07 | 8,788,014 | 239,396 | 234,924 | 2,393.96 | 2,349.24 |
| node-store | retained | 100 | len | 1 / call | 1 | 845,848 | 845,848 | 8,307,696 | 12,582 | 8,463 | 12,582 | 8,463 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 3,970,015 | 39,700.15 | 16,172,030 | 2,834,003 | 2,748,344 | 28,340.03 | 27,483.44 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 3,648,315 | 114,009.84 | 16,544,630 | 2,606,038 | 2,520,587 | 81,438.69 | 78,768.34 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 971,228 | 971,228 | 8,646,456 | 124,707 | 39,142 | 124,707 | 39,142 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 1,176,893 | 1,176,893 | 9,057,786 | 336,933 | 251,124 | 336,933 | 251,124 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 950,708 | 950,708 | 8,601,416 | 111,356 | 106,884 | 111,356 | 106,884 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 1,210,958 | 1,210,958 | 9,121,916 | 255,144 | 250,786 | 255,144 | 250,786 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 1,206,217 | 1,206,217 | 9,112,434 | 254,342 | 249,898 | 254,342 | 249,898 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 1,054,677 | 10,546.77 | 8,739,354 | 220,721 | 216,249 | 2,207.21 | 2,162.49 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 1,096,169 | 10,961.69 | 8,822,338 | 262,213 | 257,741 | 2,622.13 | 2,577.41 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 1,182,283 | 1,182,283 | 8,982,566 | 236,529 | 232,171 | 236,529 | 232,171 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 842,710 | 842,710 | 8,303,420 | 9,746 | 5,627 | 9,746 | 5,627 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 1,388,220 | 43,381.88 | 12,028,440 | 351,636 | 347,106 | 10,988.62 | 10,847.06 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 870,588 | 870,588 | 8,449,176 | 26,110 | 21,550 | 26,110 | 21,550 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 866,119 | 866,119 | 8,440,238 | 26,158 | 21,746 | 26,158 | 21,746 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,733,040 | 54,157.50 | 13,222,080 | 692,513 | 606,625 | 21,641.03 | 18,957.03 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 1,191,559 | 1,191,559 | 9,099,118 | 351,200 | 265,426 | 351,200 | 265,426 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 1,406,738 | 43,960.56 | 12,055,476 | 370,249 | 365,719 | 11,570.28 | 11,428.72 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 870,148 | 870,148 | 8,438,296 | 26,215 | 21,655 | 26,215 | 21,655 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 866,491 | 866,491 | 8,430,982 | 26,878 | 22,352 | 26,878 | 22,352 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 1,084,565 | 10,845.65 | 8,785,130 | 251,012 | 246,461 | 2,510.12 | 2,464.61 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 1,083,502 | 10,835.02 | 8,801,004 | 249,827 | 245,276 | 2,498.27 | 2,452.76 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,217,819 | 69,306.84 | 11,571,638 | 1,269,570 | 1,183,416 | 39,674.06 | 36,981.75 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 1,204,036 | 1,204,036 | 9,046,072 | 366,718 | 280,437 | 366,718 | 280,437 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 846,748 | 846,748 | 8,319,496 | 13,100 | 8,788 | 13,100 | 8,788 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 878,479 | 878,479 | 8,466,958 | 38,499 | 34,087 | 38,499 | 34,087 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 991,215 | 30,975.47 | 8,692,430 | 151,235 | 146,823 | 4,726.09 | 4,588.22 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 1,032,648 | 10,326.48 | 8,683,296 | 199,076 | 194,525 | 1,990.76 | 1,945.25 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 1,084,721 | 10,847.21 | 8,795,442 | 251,073 | 246,522 | 2,510.73 | 2,465.22 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 1,030,725 | 10,307.25 | 8,697,450 | 197,496 | 192,945 | 1,974.96 | 1,929.45 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 1,083,552 | 10,835.52 | 8,809,104 | 249,801 | 245,250 | 2,498.01 | 2,452.50 |
| node-store | stable | 100 | len | 1 / call | 1 | 846,662 | 846,662 | 8,309,324 | 13,109 | 8,797 | 13,109 | 8,797 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 4,164,756 | 41,647.56 | 16,561,512 | 3,029,513 | 2,943,527 | 30,295.13 | 29,435.27 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,948,537 | 123,391.78 | 17,145,074 | 2,911,991 | 2,826,103 | 90,999.72 | 88,315.72 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 978,495 | 978,495 | 8,660,990 | 134,044 | 48,126 | 134,044 | 48,126 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 1,341,798 | 1,341,798 | 9,387,596 | 502,128 | 416,240 | 502,128 | 416,240 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 876,686 | 876,686 | 8,453,372 | 37,769 | 33,243 | 37,769 | 33,243 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 1,219,687 | 1,219,687 | 9,139,374 | 267,627 | 262,965 | 267,627 | 262,965 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 1,201,312 | 1,201,312 | 9,102,624 | 250,842 | 246,309 | 250,842 | 246,309 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 1,073,151 | 10,731.51 | 8,776,302 | 239,044 | 234,493 | 2,390.44 | 2,344.93 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 1,127,829 | 11,278.29 | 8,885,658 | 293,722 | 289,171 | 2,937.22 | 2,891.71 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 1,190,187 | 1,190,187 | 8,998,374 | 245,720 | 241,044 | 245,720 | 241,044 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 843,015 | 843,015 | 8,304,030 | 10,176 | 5,864 | 10,176 | 5,864 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 6,874,810 | 68,748.10 | 20,369,620 | 6,044,031 | 5,958,549 | 60,440.31 | 59,585.49 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 3,096,755 | 96,773.59 | 12,813,510 | 2,265,976 | 2,180,847 | 70,811.75 | 68,151.47 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 926,826 | 926,826 | 8,503,652 | 93,930 | 90,076 | 93,930 | 90,076 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 926,093 | 926,093 | 8,502,186 | 93,197 | 89,343 | 93,197 | 89,343 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 945,660 | 315,220 | 8,555,320 | 98,530 | 94,432 | 32,843.33 | 31,477.33 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 1,035,385 | 1,035,385 | 8,874,770 | 184,668 | 180,197 | 184,668 | 180,197 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 1,371,221 | 52,739.27 | 9,406,442 | 410,272 | 405,855 | 15,779.69 | 15,609.81 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 1,331,847 | 66,592.35 | 9,459,694 | 385,875 | 381,439 | 19,293.75 | 19,071.95 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 1,253,980 | 83,598.67 | 9,217,960 | 333,390 | 329,078 | 22,226 | 21,938.53 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 1,260,976 | 12,609.76 | 9,153,952 | 430,222 | 426,368 | 4,302.22 | 4,263.68 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,186,633 | 11,866.33 | 9,009,266 | 355,841 | 351,987 | 3,558.41 | 3,519.87 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 1,174,310 | 1,174,310 | 8,982,620 | 342,449 | 257,320 | 342,449 | 257,320 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 1,026,911 | 1,026,911 | 8,673,822 | 195,251 | 191,397 | 195,251 | 191,397 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 1,106,898 | 34,590.56 | 9,343,796 | 252,999 | 249,145 | 7,906.22 | 7,785.78 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 925,807 | 925,807 | 8,483,614 | 93,965 | 90,111 | 93,965 | 90,111 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 987,160 | 30,848.75 | 9,104,320 | 148,679 | 144,825 | 4,646.22 | 4,525.78 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 924,586 | 924,586 | 8,481,172 | 93,205 | 89,351 | 93,205 | 89,351 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 1,172,232 | 1,172,232 | 8,982,464 | 340,333 | 255,204 | 340,333 | 255,204 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 2,382,707 | 74,459.59 | 11,901,414 | 1,528,751 | 1,443,622 | 47,773.47 | 45,113.19 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 1,211,558 | 1,211,558 | 9,061,116 | 379,659 | 294,530 | 379,659 | 294,530 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 842,992 | 842,992 | 8,311,984 | 12,156 | 8,302 | 12,156 | 8,302 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 1,287,822 | 12,878.22 | 9,193,644 | 456,976 | 453,122 | 4,569.76 | 4,531.22 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,107,282 | 34,602.56 | 8,832,564 | 276,436 | 272,582 | 8,638.62 | 8,518.19 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 1,283,459 | 12,834.59 | 9,184,918 | 452,613 | 448,759 | 4,526.13 | 4,487.59 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 1,258,773 | 12,587.73 | 9,153,546 | 427,981 | 424,127 | 4,279.81 | 4,241.27 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 1,022,999 | 1,022,999 | 8,663,998 | 191,358 | 187,504 | 191,358 | 187,504 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 842,884 | 842,884 | 8,301,768 | 12,143 | 8,289 | 12,143 | 8,289 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 930,315 | 930,315 | 8,526,630 | 95,463 | 91,609 | 95,463 | 91,609 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 926,644 | 926,644 | 8,519,288 | 92,774 | 88,920 | 92,774 | 88,920 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 1,076,508 | 1,076,508 | 8,781,016 | 246,448 | 159,880 | 246,448 | 159,880 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 1,163,542 | 36,360.69 | 8,945,084 | 277,126 | 273,142 | 8,660.19 | 8,535.69 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 1,196,473 | 49,853.04 | 9,028,946 | 319,540 | 315,556 | 13,314.17 | 13,148.17 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 4,044,092 | 40,440.92 | 16,320,184 | 3,190,740 | 3,105,425 | 31,907.40 | 31,054.25 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 1,383,652 | 13,836.52 | 9,413,304 | 551,295 | 547,441 | 5,512.95 | 5,474.41 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 962,133 | 962,133 | 8,548,266 | 130,380 | 126,526 | 130,380 | 126,526 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 1,205,254 | 37,664.19 | 9,046,508 | 317,221 | 313,237 | 9,913.16 | 9,788.66 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 1,171,567 | 1,171,567 | 8,975,134 | 339,611 | 254,482 | 339,611 | 254,482 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 1,210,893 | 1,210,893 | 9,053,786 | 378,937 | 293,808 | 378,937 | 293,808 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 1,186,044 | 47,441.76 | 9,018,088 | 353,581 | 349,727 | 14,143.24 | 13,989.08 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 1,231,961 | 49,278.44 | 9,099,922 | 357,211 | 353,227 | 14,288.44 | 14,129.08 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,204,972 | 1,204,972 | 9,047,944 | 373,073 | 287,944 | 373,073 | 287,944 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 1,007,594 | 1,007,594 | 8,653,188 | 175,695 | 90,566 | 175,695 | 90,566 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 842,294 | 842,294 | 8,308,588 | 11,391 | 7,537 | 11,391 | 7,537 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 1,174,297 | 1,174,297 | 8,982,594 | 342,436 | 257,307 | 342,436 | 257,307 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 1,212,412 | 1,212,412 | 9,058,824 | 381,012 | 295,883 | 381,012 | 295,883 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 1,207,040 | 1,207,040 | 9,048,080 | 375,179 | 290,050 | 375,179 | 290,050 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 1,006,350 | 1,006,350 | 8,646,700 | 174,950 | 89,821 | 174,950 | 89,821 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,284,381 | 12,843.81 | 9,194,762 | 453,459 | 449,605 | 4,534.59 | 4,496.05 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 1,258,438 | 12,584.38 | 9,150,876 | 427,665 | 423,811 | 4,276.65 | 4,238.11 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 1,187,098 | 11,870.98 | 8,996,196 | 356,214 | 352,360 | 3,562.14 | 3,523.60 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,185,595 | 11,855.95 | 9,011,190 | 354,765 | 350,911 | 3,547.65 | 3,509.11 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 7,501,413 | 75,014.13 | 21,622,826 | 6,669,333 | 6,583,507 | 66,693.33 | 65,835.07 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,306,245 | 103,320.16 | 13,232,490 | 2,474,165 | 2,388,713 | 77,317.66 | 74,647.28 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 853,351 | 853,351 | 8,356,702 | 20,269 | 16,092 | 20,269 | 16,092 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 852,464 | 852,464 | 8,354,928 | 19,382 | 15,205 | 19,382 | 15,205 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 946,481 | 315,493.67 | 8,556,962 | 99,894 | 95,620 | 33,298 | 31,873.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 958,870 | 958,870 | 8,721,740 | 109,298 | 104,507 | 109,298 | 104,507 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 1,383,881 | 53,226.19 | 9,431,762 | 424,390 | 419,730 | 16,322.69 | 16,143.46 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 1,343,542 | 67,177.10 | 9,483,084 | 399,657 | 394,833 | 19,982.85 | 19,741.65 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 1,264,339 | 84,289.27 | 9,238,678 | 345,481 | 340,841 | 23,032.07 | 22,722.73 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 1,203,562 | 12,035.62 | 9,039,124 | 371,809 | 367,632 | 3,718.09 | 3,676.32 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,129,219 | 11,292.19 | 8,894,438 | 297,428 | 293,251 | 2,974.28 | 2,932.51 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 1,184,310 | 1,184,310 | 9,002,620 | 351,148 | 265,696 | 351,148 | 265,696 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 875,457 | 875,457 | 8,370,914 | 41,472 | 37,295 | 41,472 | 37,295 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 1,107,854 | 34,620.44 | 9,345,708 | 251,234 | 247,057 | 7,851.06 | 7,720.53 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 853,425 | 853,425 | 8,338,850 | 20,282 | 16,105 | 20,282 | 16,105 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 1,062,324 | 33,197.62 | 9,254,648 | 221,986 | 217,809 | 6,937.06 | 6,806.53 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 852,050 | 852,050 | 8,336,100 | 19,368 | 15,191 | 19,368 | 15,191 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,179,876 | 1,179,876 | 8,997,752 | 346,676 | 261,224 | 346,676 | 261,224 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 2,434,938 | 76,091.81 | 12,005,876 | 1,578,261 | 1,492,809 | 49,320.66 | 46,650.28 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 1,217,235 | 1,217,235 | 9,072,470 | 384,035 | 298,583 | 384,035 | 298,583 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 844,939 | 844,939 | 8,315,878 | 12,802 | 8,639 | 12,802 | 8,639 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 1,230,408 | 12,304.08 | 9,078,816 | 398,563 | 394,386 | 3,985.63 | 3,943.86 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,039,396 | 32,481.12 | 8,696,792 | 207,551 | 203,374 | 6,485.97 | 6,355.44 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 1,226,045 | 12,260.45 | 9,070,090 | 394,200 | 390,023 | 3,942 | 3,900.23 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 1,201,359 | 12,013.59 | 9,038,718 | 369,568 | 365,391 | 3,695.68 | 3,653.91 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 871,534 | 871,534 | 8,361,068 | 37,568 | 33,391 | 37,568 | 33,391 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 844,831 | 844,831 | 8,305,662 | 12,789 | 8,626 | 12,789 | 8,626 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 858,093 | 858,093 | 8,382,186 | 21,904 | 17,727 | 21,904 | 17,727 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 854,167 | 854,167 | 8,374,334 | 18,950 | 14,773 | 18,950 | 14,773 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 1,238,167 | 1,238,167 | 9,104,334 | 406,345 | 319,495 | 406,345 | 319,495 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 1,096,704 | 34,272 | 8,811,408 | 207,494 | 203,187 | 6,484.19 | 6,349.59 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 1,128,566 | 47,023.58 | 8,893,132 | 249,593 | 245,286 | 10,399.71 | 10,220.25 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 4,063,517 | 40,635.17 | 16,359,034 | 3,211,035 | 3,125,398 | 32,110.35 | 31,253.98 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 1,326,904 | 13,269.04 | 9,299,808 | 492,864 | 488,687 | 4,928.64 | 4,886.87 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 889,319 | 889,319 | 8,402,638 | 56,567 | 52,390 | 56,567 | 52,390 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 1,136,164 | 35,505.12 | 8,908,328 | 246,563 | 242,256 | 7,705.09 | 7,570.50 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 1,178,922 | 1,178,922 | 8,989,844 | 345,967 | 260,515 | 345,967 | 260,515 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 1,216,281 | 1,216,281 | 9,064,562 | 383,326 | 297,874 | 383,326 | 297,874 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 1,116,427 | 44,657.08 | 8,878,854 | 283,607 | 279,430 | 11,344.28 | 11,177.20 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 1,164,335 | 46,573.40 | 8,964,670 | 286,923 | 282,616 | 11,476.92 | 11,304.64 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,214,288 | 1,214,288 | 9,066,576 | 381,088 | 295,636 | 381,088 | 295,636 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 935,245 | 935,245 | 8,508,490 | 102,045 | 16,593 | 102,045 | 16,593 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 843,952 | 843,952 | 8,311,904 | 12,050 | 7,887 | 12,050 | 7,887 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 1,184,297 | 1,184,297 | 9,002,594 | 351,135 | 265,683 | 351,135 | 265,683 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 1,220,291 | 1,220,291 | 9,074,582 | 387,590 | 302,138 | 387,590 | 302,138 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 1,218,712 | 1,218,712 | 9,071,424 | 385,550 | 300,098 | 385,550 | 300,098 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 934,001 | 934,001 | 8,502,002 | 101,300 | 15,848 | 101,300 | 15,848 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,226,967 | 12,269.67 | 9,079,934 | 395,046 | 390,869 | 3,950.46 | 3,908.69 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 1,201,024 | 12,010.24 | 9,036,048 | 369,252 | 365,075 | 3,692.52 | 3,650.75 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 1,129,684 | 11,296.84 | 8,881,368 | 297,801 | 293,624 | 2,978.01 | 2,936.24 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,128,181 | 11,281.81 | 8,896,362 | 296,352 | 292,175 | 2,963.52 | 2,921.75 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 2,448,624 | 76,519.50 | 12,033,248 | 1,593,710 | 1,508,101 | 49,803.44 | 47,128.16 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 1,152,080 | 1,152,080 | 8,942,160 | 319,960 | 234,341 | 319,960 | 234,341 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 1,033,231 | 1,033,231 | 8,704,462 | 201,111 | 115,492 | 201,111 | 115,492 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 842,966 | 842,966 | 8,311,932 | 12,131 | 8,277 | 12,131 | 8,277 |
| rtree | retained | 100 | len | 1 / call | 1 | 842,877 | 842,877 | 8,301,754 | 12,137 | 8,283 | 12,137 | 8,283 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,933,437 | 39,334.37 | 16,098,874 | 3,080,299 | 2,994,956 | 30,802.99 | 29,949.56 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,959,037 | 61,219.91 | 11,054,074 | 1,104,123 | 1,018,514 | 34,503.84 | 31,828.56 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 1,032,977 | 1,032,977 | 8,727,954 | 198,821 | 113,193 | 198,821 | 113,193 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 1,032,977 | 1,032,977 | 8,727,954 | 198,821 | 113,193 | 198,821 | 113,193 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 933,440 | 933,440 | 8,504,880 | 101,320 | 15,701 | 101,320 | 15,701 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 935,435 | 935,435 | 8,532,870 | 101,279 | 15,651 | 101,279 | 15,651 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 1,030,982 | 1,030,982 | 8,699,964 | 198,862 | 113,243 | 198,862 | 113,243 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 938,793 | 938,793 | 8,573,586 | 104,249 | 100,023 | 104,249 | 100,023 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 933,520 | 933,520 | 8,563,040 | 100,501 | 96,275 | 100,501 | 96,275 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 1,092,073 | 10,920.73 | 8,882,146 | 257,665 | 253,439 | 2,576.65 | 2,534.39 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 1,018,070 | 10,180.70 | 8,734,140 | 183,662 | 179,436 | 1,836.62 | 1,794.36 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 1,018,592 | 10,185.92 | 8,735,184 | 184,184 | 179,958 | 1,841.84 | 1,799.58 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 1,415,403 | 14,154.03 | 9,528,806 | 580,995 | 576,769 | 5,809.95 | 5,767.69 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 996,588 | 9,965.88 | 8,691,176 | 162,180 | 157,954 | 1,621.80 | 1,579.54 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 940,862 | 940,862 | 8,577,724 | 106,924 | 102,698 | 106,924 | 102,698 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 931,744 | 931,744 | 8,559,488 | 99,184 | 94,958 | 99,184 | 94,958 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 984,365 | 984,365 | 8,664,730 | 130,171 | 125,954 | 130,171 | 125,954 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 2,437,450 | 76,170.31 | 12,010,900 | 1,580,208 | 1,494,404 | 49,381.50 | 46,700.12 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 1,310,462 | 1,310,462 | 9,258,924 | 477,375 | 391,550 | 477,375 | 391,550 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 1,194,075 | 1,194,075 | 9,026,150 | 360,988 | 275,163 | 360,988 | 275,163 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 844,031 | 844,031 | 8,314,062 | 12,485 | 8,436 | 12,485 | 8,436 |
| rtree | stable | 100 | len | 1 / call | 1 | 843,942 | 843,942 | 8,303,884 | 12,491 | 8,442 | 12,491 | 8,442 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,067,593 | 40,675.93 | 16,367,186 | 3,215,577 | 3,130,012 | 32,155.77 | 31,300.12 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 2,132,707 | 66,647.09 | 11,401,414 | 1,275,465 | 1,189,661 | 39,858.28 | 37,176.91 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 1,192,176 | 1,192,176 | 9,046,352 | 359,162 | 273,337 | 359,162 | 273,337 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 1,192,176 | 1,192,176 | 9,046,352 | 359,162 | 273,337 | 359,162 | 273,337 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 934,358 | 934,358 | 8,506,716 | 101,271 | 15,446 | 101,271 | 15,446 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 934,283 | 934,283 | 8,530,566 | 101,269 | 15,444 | 101,269 | 15,444 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 1,192,251 | 1,192,251 | 9,022,502 | 359,164 | 273,339 | 359,164 | 273,339 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 939,906 | 939,906 | 8,575,812 | 105,148 | 100,725 | 105,148 | 100,725 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 854,185 | 854,185 | 8,404,370 | 20,752 | 16,215 | 20,752 | 16,215 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 1,104,102 | 11,041.02 | 8,906,204 | 269,931 | 265,508 | 2,699.31 | 2,655.08 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 1,029,243 | 10,292.43 | 8,756,486 | 195,072 | 190,649 | 1,950.72 | 1,906.49 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 1,026,539 | 10,265.39 | 8,751,078 | 192,368 | 187,945 | 1,923.68 | 1,879.45 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,472,426 | 14,724.26 | 9,642,852 | 638,255 | 633,832 | 6,382.55 | 6,338.32 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 1,009,809 | 10,098.09 | 8,717,618 | 175,638 | 171,215 | 1,756.38 | 1,712.15 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 942,684 | 942,684 | 8,581,368 | 108,532 | 104,109 | 108,532 | 104,109 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 852,184 | 852,184 | 8,400,368 | 19,210 | 14,673 | 19,210 | 14,673 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 988,869 | 988,869 | 8,673,738 | 133,400 | 128,998 | 133,400 | 128,998 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 938,870 | 938,870 | 8,493,740 | 109,078 | 104,985 | 109,078 | 104,985 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 991,220 | 9,912.20 | 8,598,440 | 161,428 | 157,335 | 1,614.28 | 1,573.35 |
| set | retained | 100 | any-first | 1 / keys | 1 | 938,852 | 938,852 | 8,493,704 | 109,060 | 104,967 | 109,060 | 104,967 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 991,200 | 9,912 | 8,598,400 | 161,408 | 157,315 | 1,614.08 | 1,573.15 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,959,266 | 19,592.66 | 10,538,532 | 1,129,522 | 1,044,154 | 11,295.22 | 10,441.54 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,414,822 | 44,213.19 | 9,449,644 | 584,992 | 499,624 | 18,281 | 15,613.25 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 920,915 | 920,915 | 8,461,830 | 91,171 | 6,042 | 91,171 | 6,042 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 1,061,993 | 33,187.28 | 9,263,986 | 207,556 | 203,330 | 6,486.12 | 6,354.06 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 1,059,829 | 33,119.66 | 9,259,658 | 205,392 | 201,166 | 6,418.50 | 6,286.44 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 2,089,126 | 20,891.26 | 10,800,252 | 1,260,636 | 1,173,805 | 12,606.36 | 11,738.05 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 2,966,537 | 29,665.37 | 12,561,074 | 2,136,642 | 2,051,150 | 21,366.42 | 20,511.50 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 1,736,926 | 17,369.26 | 10,103,852 | 911,285 | 824,477 | 9,112.85 | 8,244.77 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,506,265 | 25,062.65 | 11,652,530 | 1,676,824 | 1,591,332 | 16,768.24 | 15,913.32 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,374,924 | 42,966.38 | 9,885,848 | 541,470 | 455,969 | 16,920.94 | 14,249.03 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,725,512 | 53,922.25 | 10,587,024 | 892,058 | 806,557 | 27,876.81 | 25,204.91 |
| set | retained | 100 | find-first | 1 / keys | 1 | 938,837 | 938,837 | 8,495,674 | 109,026 | 104,933 | 109,026 | 104,933 |
| set | retained | 100 | find-last | 100 / keys | 1 | 990,900 | 9,909 | 8,599,800 | 161,089 | 156,996 | 1,610.89 | 1,569.96 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 990,527 | 9,905.27 | 8,599,054 | 161,177 | 157,084 | 1,611.77 | 1,570.84 |
| set | retained | 100 | first | 1 / call | 1 | 939,238 | 939,238 | 8,498,476 | 109,408 | 105,315 | 109,408 | 105,315 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 989,498 | 9,894.98 | 8,596,996 | 160,301 | 156,208 | 1,603.01 | 1,562.08 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 990,265 | 9,902.65 | 8,606,530 | 160,992 | 156,899 | 1,609.92 | 1,568.99 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 2,956,450 | 29,564.50 | 12,540,900 | 2,127,317 | 2,040,496 | 21,273.17 | 20,404.96 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 1,061,547 | 33,173.34 | 9,253,094 | 207,205 | 202,979 | 6,475.16 | 6,343.09 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 1,042,839 | 32,588.72 | 9,215,678 | 204,337 | 200,111 | 6,385.53 | 6,253.47 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,401,374 | 43,792.94 | 9,938,748 | 546,975 | 461,474 | 17,092.97 | 14,421.06 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,750,372 | 54,699.12 | 10,636,744 | 895,973 | 810,472 | 27,999.16 | 25,327.25 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 1,020,687 | 1,020,687 | 8,679,374 | 189,729 | 104,361 | 189,729 | 104,361 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 1,735,170 | 17,351.70 | 10,104,340 | 909,491 | 822,683 | 9,094.91 | 8,226.83 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,496,272 | 24,962.72 | 11,636,544 | 1,667,928 | 1,582,436 | 16,679.28 | 15,824.36 |
| set | retained | 100 | is-empty | 1 / call | 1 | 841,928 | 841,928 | 8,309,856 | 12,127 | 8,273 | 12,127 | 8,273 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 950,098 | 38,003.92 | 8,528,196 | 121,031 | 116,938 | 4,841.24 | 4,677.52 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 991,375 | 9,913.75 | 8,600,750 | 162,178 | 158,085 | 1,621.78 | 1,580.85 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 952,060 | 29,751.88 | 8,522,120 | 122,863 | 118,770 | 3,839.47 | 3,711.56 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 959,967 | 29,998.97 | 8,555,934 | 130,824 | 126,731 | 4,088.25 | 3,960.34 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 997,633 | 9,976.33 | 8,621,266 | 168,360 | 164,267 | 1,683.60 | 1,642.67 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 955,209 | 29,850.28 | 8,536,418 | 125,936 | 121,843 | 3,935.50 | 3,807.59 |
| set | retained | 100 | last | 1 / call | 1 | 943,480 | 943,480 | 8,504,960 | 113,669 | 109,576 | 113,669 | 109,576 |
| set | retained | 100 | len | 1 / call | 1 | 841,842 | 841,842 | 8,299,684 | 12,136 | 8,282 | 12,136 | 8,282 |
| set | retained | 100 | new-empty | 1 / call | 1 | 1,087,815 | 1,087,815 | 8,791,630 | 258,571 | 172,003 | 258,571 | 172,003 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 3,269,059 | 102,158.09 | 13,166,118 | 2,417,987 | 2,332,619 | 75,562.09 | 72,894.34 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 3,250,083 | 101,565.09 | 13,126,166 | 2,398,805 | 2,313,437 | 74,962.66 | 72,294.91 |
| set | retained | 100 | populate | 100 / entry | 1 | 2,674,618 | 26,746.18 | 13,581,236 | 1,823,353 | 1,738,054 | 18,233.53 | 17,380.54 |
| set | retained | 100 | range-empty | 1 / call | 1 | 938,401 | 938,401 | 8,496,802 | 109,185 | 105,092 | 109,185 | 105,092 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 965,132 | 30,160.38 | 8,566,264 | 134,779 | 130,686 | 4,211.84 | 4,083.94 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 974,295 | 30,446.72 | 8,592,590 | 141,943 | 137,726 | 4,435.72 | 4,303.94 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 966,808 | 30,212.75 | 8,577,616 | 134,456 | 130,239 | 4,201.75 | 4,069.97 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 973,664 | 30,427 | 8,599,328 | 141,236 | 137,019 | 4,413.62 | 4,281.84 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 839,140 | 839,140 | 8,306,280 | 9,046 | 5,192 | 9,046 | 5,192 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 1,551,608 | 48,487.75 | 10,239,216 | 697,209 | 611,708 | 21,787.78 | 19,115.88 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 3,291,903 | 102,871.97 | 13,719,806 | 2,437,504 | 2,352,003 | 76,172 | 73,500.09 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,407,206 | 44,072.06 | 15,436,412 | 3,576,898 | 3,491,530 | 35,768.98 | 34,915.30 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 1,535,206 | 47,975.19 | 10,202,412 | 696,685 | 611,184 | 21,771.41 | 19,099.50 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 3,300,469 | 103,139.66 | 13,732,938 | 2,446,108 | 2,360,607 | 76,440.88 | 73,768.97 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,374,580 | 42,955.62 | 9,893,160 | 541,304 | 455,803 | 16,915.75 | 14,243.84 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,725,152 | 53,911 | 10,594,304 | 891,876 | 806,375 | 27,871.12 | 25,199.22 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 1,067,527 | 10,675.27 | 8,761,054 | 238,254 | 234,161 | 2,382.54 | 2,341.61 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 951,333 | 29,729.16 | 8,528,666 | 122,060 | 117,967 | 3,814.38 | 3,686.47 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 953,881 | 29,808.78 | 8,541,762 | 124,757 | 120,664 | 3,898.66 | 3,770.75 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 2,500,160 | 25,001.60 | 11,620,320 | 1,674,389 | 1,587,581 | 16,743.89 | 15,875.81 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 5,658,832 | 28,294.16 | 24,585,664 | 3,999,887 | 3,828,882 | 19,999.44 | 19,144.41 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 948,319 | 948,319 | 8,512,638 | 115,998 | 111,458 | 115,998 | 111,458 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 1,003,314 | 10,033.14 | 8,622,628 | 170,993 | 166,453 | 1,709.93 | 1,664.53 |
| set | stable | 100 | any-first | 1 / keys | 1 | 948,301 | 948,301 | 8,512,602 | 115,980 | 111,440 | 115,980 | 111,440 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 1,003,294 | 10,032.94 | 8,622,588 | 170,973 | 166,433 | 1,709.73 | 1,664.33 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,154,396 | 21,543.96 | 10,928,792 | 1,322,037 | 1,236,222 | 13,220.37 | 12,362.22 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,604,441 | 50,138.78 | 9,828,882 | 772,082 | 686,267 | 24,127.56 | 21,445.84 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 924,238 | 924,238 | 8,468,476 | 91,879 | 6,555 | 91,879 | 6,555 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 1,203,278 | 37,602.44 | 9,546,556 | 345,155 | 340,614 | 10,786.09 | 10,644.19 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 1,201,114 | 37,534.81 | 9,542,228 | 342,991 | 338,450 | 10,718.47 | 10,576.56 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 2,059,161 | 20,591.61 | 10,740,322 | 1,227,247 | 1,140,067 | 12,272.47 | 11,400.67 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 3,231,699 | 32,316.99 | 13,091,398 | 2,410,032 | 2,324,303 | 24,100.32 | 23,243.03 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 1,894,769 | 18,947.69 | 10,419,538 | 1,070,813 | 983,544 | 10,708.13 | 9,835.44 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,147,527 | 31,475.27 | 12,935,054 | 2,325,746 | 2,240,017 | 23,257.46 | 22,400.17 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,664,982 | 52,030.69 | 10,465,964 | 827,730 | 741,925 | 25,866.56 | 23,185.16 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 1,844,027 | 57,625.84 | 10,824,054 | 1,006,775 | 920,970 | 31,461.72 | 28,780.31 |
| set | stable | 100 | find-first | 1 / keys | 1 | 948,286 | 948,286 | 8,514,572 | 115,946 | 111,406 | 115,946 | 111,406 |
| set | stable | 100 | find-last | 100 / keys | 1 | 1,002,994 | 10,029.94 | 8,623,988 | 170,654 | 166,114 | 1,706.54 | 1,661.14 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 1,002,621 | 10,026.21 | 8,623,242 | 170,742 | 166,202 | 1,707.42 | 1,662.02 |
| set | stable | 100 | first | 1 / call | 1 | 948,687 | 948,687 | 8,517,374 | 116,328 | 111,788 | 116,328 | 111,788 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 1,002,812 | 10,028.12 | 8,623,624 | 169,870 | 165,330 | 1,698.70 | 1,653.30 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 1,003,579 | 10,035.79 | 8,633,158 | 170,561 | 166,021 | 1,705.61 | 1,660.21 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 3,164,263 | 31,642.63 | 12,956,526 | 2,333,122 | 2,245,845 | 23,331.22 | 22,458.45 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 1,202,832 | 37,588.50 | 9,535,664 | 344,804 | 340,263 | 10,775.12 | 10,633.22 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 1,183,668 | 36,989.62 | 9,497,336 | 341,936 | 337,395 | 10,685.50 | 10,543.59 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,690,285 | 52,821.41 | 10,516,570 | 832,200 | 746,384 | 26,006.25 | 23,324.50 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 1,869,495 | 58,421.72 | 10,874,990 | 1,011,410 | 925,594 | 31,606.56 | 28,924.81 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 1,188,833 | 1,188,833 | 9,015,666 | 355,965 | 270,150 | 355,965 | 270,150 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 1,894,154 | 18,941.54 | 10,422,308 | 1,070,160 | 982,891 | 10,701.60 | 9,828.91 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,142,939 | 31,429.39 | 12,929,878 | 2,317,858 | 2,232,015 | 23,178.58 | 22,320.15 |
| set | stable | 100 | is-empty | 1 / call | 1 | 845,037 | 845,037 | 8,316,074 | 12,621 | 8,572 | 12,621 | 8,572 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 961,320 | 38,452.80 | 8,550,640 | 128,287 | 123,747 | 5,131.48 | 4,949.88 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 1,004,689 | 10,046.89 | 8,627,378 | 171,747 | 167,207 | 1,717.47 | 1,672.07 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 963,507 | 30,109.59 | 8,545,014 | 130,565 | 126,025 | 4,080.16 | 3,938.28 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 972,015 | 30,375.47 | 8,580,030 | 138,906 | 134,366 | 4,340.81 | 4,198.94 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 1,012,019 | 10,120.19 | 8,650,038 | 179,001 | 174,461 | 1,790.01 | 1,744.61 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 966,395 | 30,199.84 | 8,558,790 | 133,377 | 128,837 | 4,168.03 | 4,026.16 |
| set | stable | 100 | last | 1 / call | 1 | 872,668 | 872,668 | 8,363,336 | 40,328 | 35,788 | 40,328 | 35,788 |
| set | stable | 100 | len | 1 / call | 1 | 844,951 | 844,951 | 8,305,902 | 12,630 | 8,581 | 12,630 | 8,581 |
| set | stable | 100 | new-empty | 1 / call | 1 | 1,240,319 | 1,240,319 | 9,096,638 | 409,288 | 322,504 | 409,288 | 322,504 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 3,618,711 | 113,084.72 | 13,865,422 | 2,764,774 | 2,679,072 | 86,399.19 | 83,721 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 3,595,632 | 112,363.50 | 13,817,264 | 2,741,710 | 2,656,008 | 85,678.44 | 83,000.25 |
| set | stable | 100 | populate | 100 / entry | 1 | 3,069,271 | 30,692.71 | 14,370,542 | 2,216,770 | 2,131,132 | 22,167.70 | 21,311.32 |
| set | stable | 100 | range-empty | 1 / call | 1 | 868,845 | 868,845 | 8,357,690 | 35,884 | 31,344 | 35,884 | 31,344 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 976,686 | 30,521.44 | 8,589,372 | 143,259 | 138,719 | 4,476.84 | 4,334.97 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 983,220 | 30,725.62 | 8,610,440 | 150,243 | 145,713 | 4,695.09 | 4,553.53 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 975,953 | 30,498.53 | 8,595,906 | 142,976 | 138,446 | 4,468 | 4,326.44 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 982,825 | 30,713.28 | 8,617,650 | 149,772 | 145,242 | 4,680.38 | 4,538.81 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 842,604 | 842,604 | 8,313,208 | 9,571 | 5,522 | 9,571 | 5,522 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,772,238 | 55,382.44 | 10,680,476 | 914,153 | 828,337 | 28,567.28 | 25,885.53 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 3,608,332 | 112,760.38 | 14,352,664 | 2,750,247 | 2,664,431 | 85,945.22 | 83,263.47 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,850,287 | 48,502.87 | 16,322,574 | 4,017,450 | 3,931,635 | 40,174.50 | 39,316.35 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,755,380 | 54,855.62 | 10,642,760 | 913,629 | 827,813 | 28,550.91 | 25,869.16 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 3,616,898 | 113,028.06 | 14,365,796 | 2,758,851 | 2,673,035 | 86,214.09 | 83,532.34 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,664,861 | 52,026.91 | 10,473,722 | 827,559 | 741,754 | 25,861.22 | 23,179.81 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 1,843,906 | 57,622.06 | 10,831,812 | 1,006,604 | 920,799 | 31,456.38 | 28,774.97 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 1,080,841 | 10,808.41 | 8,787,682 | 247,823 | 243,283 | 2,478.23 | 2,432.83 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 962,780 | 30,086.88 | 8,551,560 | 129,762 | 125,222 | 4,055.06 | 3,913.19 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 965,304 | 30,165.75 | 8,564,608 | 132,214 | 127,674 | 4,131.69 | 3,989.81 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 2,643,820 | 26,438.20 | 11,907,640 | 1,819,753 | 1,732,484 | 18,197.53 | 17,324.84 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 6,517,141 | 32,585.71 | 26,302,282 | 4,869,994 | 4,698,413 | 24,349.97 | 23,492.06 |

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
| cell | retained | 100 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | get | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 19,456 (256) |
| cell | retained | 100 | replace_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | replace_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,200 (-256) |
| cell | retained | 100 | set_grow | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_same_size | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_shrink | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | edit_each_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | get | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 19,456 (256) |
| cell | stable | 100 | replace_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | replace_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,200 (-256) |
| cell | stable | 100 | set_grow | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_same_size | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_shrink | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,456 → 19,456 (0) |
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
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 23,552 (-13,312) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 37,376 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 36,864 (17,664) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 23,552 (-13,312) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 37,376 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,864 (17,664) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 23,552 (-13,312) |
| hash-set | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 37,376 (512) |
| hash-set | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 36,864 (17,664) |
| hash-set | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 23,552 (-13,312) |
| hash-set | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates16 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates4 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_duplicates64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new16 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new4 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_batch_new64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 37,376 (512) |
| hash-set | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,864 (17,664) |
| hash-set | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
| hash-set | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,864 → 36,864 (0) |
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
- Runner: `a57bdbd0667d4c027ec3e5139951ad57dd052f8f3606b40fa2a29fb927e7bcdf`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `b5d3aed9e3b20a4fb5397b529b6f30203fc3bfb7c5966d070cb2d399699776ea` (the stored gzip bytes); generator SHA-256: `3b25f592d40df1d03fddcdd03e59bdf4d511607efd66050b10b8914eb00bec93`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,048,652 | `8133f91e382fb030ba76edb328ba67cedb33f3f3f2c671cb69414a071abbbdc1` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,048,697 | `cc57cee06324f1c4f1f5eb84992b7b741480acd8837ed615e865ca9d63596dca` |
| [blob-retained](artifacts/blob-retained.wasm) | 999,882 | `05536cf202a5831a31d03cb013174323bf89820ecdd683aaae268056427f3346` |
| [blob-stable](artifacts/blob-stable.wasm) | 999,906 | `1fd989814919cca4c902b29917c71bffaff02e3c0c511a2e96ca66ec12bd1c93` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,043,426 | `cab049292bdd4ac3afe4b6cfd5d5036a4a250cf0045462f3a1107c7576b749c3` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,043,479 | `099f1667bd4072de87c299812817fd272b56434ab232c1b6a57d1967185641dc` |
| [cell-retained](artifacts/cell-retained.wasm) | 999,126 | `063951e3d7ba4bd75bb1a72a03654bda104f3feb45b95b36d718db4795a6b4e7` |
| [cell-stable](artifacts/cell-stable.wasm) | 998,813 | `3444f575c3bb0188ac64be91d2912ec59f5935e3484e25402954755fde46d0fb` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,048,201 | `54189211a64215ca9c5dfe7adad5ec6673f4a23fd1c9ebd77754b488d4208955` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,048,246 | `7757df521c9d0db62f41790efd7b51100a5f4e8d3d95e54572f686bc6900aa61` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,123,778 | `c693879fe44e107bfaf6a8cbdd74f418a15d8657ea210e47970429e9a8733a6d` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,123,831 | `a5ba0bd0c0a090b01c523c0450cdb3f05ece3a864d74791f3b6c6b78faebebda` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,101,906 | `fcac4ba7d43e290ce71f8d63ab147be8d968a3e395f98fecdb30eb6f9763414d` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,101,959 | `15fd3b01483128575e2cdb64de04c3d73bfbc3f37ed24d70fdfd8550fa4d282b` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,044,546 | `7a4d218e4b3818df0eeec7d133d66edfd1c1a416374d5a9a6f34afab9942b36d` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,044,966 | `dd562490dfcdf5a7bd9548aba81bfd6181d0a78c275c3f369ee6c9340c55575b` |
| [map-retained](artifacts/map-retained.wasm) | 1,290,659 | `02a8adfc57bc95aecff1a6333323149fa96a8751bbc252b852ce9debfdb46154` |
| [map-stable](artifacts/map-stable.wasm) | 1,289,621 | `b8e5d534999a73b394216d8d107c17794216f8f8c57079c60fefec0960ba5bcf` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,112,874 | `646be75be4468ee1bb8ff965fc717d284adef9adb0038a7ffcd92c3f66050a06` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,112,929 | `86b4afc18d73de230bdfaa29366938b29338e7402514d504af254794a2099602` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,108,146 | `55c51cfcb4a56422e091c6f87a35581ef1387edcbe56fab959b6922b51ea778c` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,107,774 | `1389d0d5ec5b3a91d47236a4c2da9be5638b849933adfdfadb1a1847a4dc3cd9` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,026,883 | `33504d14c3432551a692470b34f2444f650b05b3a495bcf06641cf52fed33d5d` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,026,907 | `a0dee66dc8c511850c2cf8f7f5e87f9342cc83dcd00a22592a82c312d3cbedfa` |
| [set-retained](artifacts/set-retained.wasm) | 1,214,084 | `254b9d673f96a9b3675c7ec3c62712c146296675674048ffa6e91752e89cfa15` |
| [set-stable](artifacts/set-stable.wasm) | 1,214,156 | `eec1753f446e76e767ac8a832dd9bf497e4eb7e4ff0abbe84d4016f0498c9071` |
