# cdk-rsx collection API benchmark — 2026-10-19 04:21:53 UTC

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 1,200,899 | 37,528.09 | 9,537,798 | 342,179 | 258,716 | 10,693.09 | 8,084.88 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 1,008,961 | 1,008,961 | 8,655,922 | 172,328 | 88,865 | 172,328 | 88,865 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 848,134 | 848,134 | 8,334,268 | 12,060 | 8,145 | 12,060 | 8,145 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,028,889 | 32,152.78 | 9,187,778 | 170,090 | 166,055 | 5,315.31 | 5,189.22 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 930,564 | 930,564 | 8,493,128 | 93,988 | 90,073 | 93,988 | 90,073 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 848,403 | 848,403 | 8,328,806 | 12,288 | 8,373 | 12,288 | 8,373 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 847,134 | 847,134 | 8,320,268 | 12,053 | 8,138 | 12,053 | 8,138 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 943,626 | 18,502.47 | 8,529,252 | 106,955 | 103,040 | 2,097.16 | 2,020.39 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 953,502 | 9,535.02 | 8,549,004 | 116,831 | 112,916 | 1,168.31 | 1,129.16 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 943,619 | 18,502.33 | 8,529,238 | 106,948 | 103,033 | 2,097.02 | 2,020.25 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 953,495 | 9,534.95 | 8,548,990 | 116,824 | 112,909 | 1,168.24 | 1,129.09 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 945,183 | 18,533 | 8,534,366 | 106,977 | 103,062 | 2,097.59 | 2,020.82 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 954,598 | 9,545.98 | 8,553,196 | 116,853 | 112,938 | 1,168.53 | 1,129.38 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 928,105 | 928,105 | 8,484,210 | 92,975 | 89,060 | 92,975 | 89,060 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,074 | 29,283.56 | 8,502,148 | 101,944 | 98,029 | 3,185.75 | 3,063.41 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 949,500 | 9,495 | 8,517,000 | 115,344 | 111,429 | 1,153.44 | 1,114.29 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 935,714 | 29,241.06 | 8,489,428 | 101,558 | 97,643 | 3,173.69 | 3,051.34 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 955,727 | 29,866.47 | 8,549,454 | 98,945 | 94,910 | 3,092.03 | 2,965.94 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 929,845 | 929,845 | 8,497,690 | 93,771 | 89,856 | 93,771 | 89,856 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 930,499 | 930,499 | 8,498,998 | 93,698 | 89,783 | 93,698 | 89,783 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 950,797 | 9,507.97 | 8,529,594 | 114,818 | 110,903 | 1,148.18 | 1,109.03 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 936,509 | 29,265.91 | 8,509,018 | 101,303 | 97,388 | 3,165.72 | 3,043.38 |
| append-log | retained | 100 | len | 1 / call | 1 | 847,048 | 847,048 | 8,310,096 | 12,062 | 8,147 | 12,062 | 8,147 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 848,115 | 848,115 | 8,332,230 | 12,060 | 8,145 | 12,060 | 8,145 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 1,657,928 | 16,579.28 | 11,547,856 | 744,787 | 658,818 | 7,447.87 | 6,588.18 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 1,054,137 | 10,541.37 | 8,742,274 | 217,036 | 133,573 | 2,170.36 | 1,335.73 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 1,020,716 | 31,897.38 | 8,675,432 | 183,615 | 100,152 | 5,737.97 | 3,129.75 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 925,081 | 925,081 | 8,484,162 | 87,980 | 4,517 | 87,980 | 4,517 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 1,008,852 | 1,008,852 | 8,651,704 | 171,751 | 88,288 | 171,751 | 88,288 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 846,879 | 846,879 | 8,321,758 | 11,749 | 7,834 | 11,749 | 7,834 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 954,806 | 29,837.69 | 8,537,612 | 98,578 | 94,543 | 3,080.56 | 2,954.47 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 936,105 | 117,013.12 | 8,500,210 | 95,125 | 91,210 | 11,890.62 | 11,401.25 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 1,345,159 | 42,036.22 | 9,826,318 | 486,439 | 402,618 | 15,201.22 | 12,581.81 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 1,169,663 | 1,169,663 | 8,977,326 | 332,794 | 249,094 | 332,794 | 249,094 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 848,966 | 848,966 | 8,335,932 | 12,656 | 8,531 | 12,656 | 8,531 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,027,421 | 32,106.91 | 9,184,842 | 168,622 | 164,256 | 5,269.44 | 5,133 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 931,318 | 931,318 | 8,494,636 | 94,506 | 90,381 | 94,506 | 90,381 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 849,235 | 849,235 | 8,330,470 | 12,884 | 8,759 | 12,884 | 8,759 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 847,966 | 847,966 | 8,321,932 | 12,649 | 8,524 | 12,649 | 8,524 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 943,938 | 18,508.59 | 8,529,876 | 107,031 | 102,906 | 2,098.65 | 2,017.76 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 953,638 | 9,536.38 | 8,549,276 | 116,731 | 112,606 | 1,167.31 | 1,126.06 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 943,931 | 18,508.45 | 8,529,862 | 107,024 | 102,899 | 2,098.51 | 2,017.63 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 953,631 | 9,536.31 | 8,549,262 | 116,724 | 112,599 | 1,167.24 | 1,125.99 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 945,495 | 18,539.12 | 8,534,990 | 107,053 | 102,928 | 2,099.08 | 2,018.20 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 954,734 | 9,547.34 | 8,553,468 | 116,753 | 112,628 | 1,167.53 | 1,126.28 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 928,633 | 928,633 | 8,485,266 | 93,503 | 89,257 | 93,503 | 89,257 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,258 | 29,289.31 | 8,502,516 | 102,128 | 97,882 | 3,191.50 | 3,058.81 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 949,420 | 9,494.20 | 8,516,840 | 115,264 | 111,018 | 1,152.64 | 1,110.18 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 935,986 | 29,249.56 | 8,489,972 | 101,830 | 97,584 | 3,182.19 | 3,049.50 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 957,243 | 29,913.84 | 8,552,486 | 100,461 | 96,216 | 3,139.41 | 3,006.75 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 930,501 | 930,501 | 8,499,002 | 94,191 | 90,066 | 94,191 | 90,066 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 930,717 | 930,717 | 8,499,434 | 94,037 | 89,791 | 94,037 | 89,791 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 950,933 | 9,509.33 | 8,529,866 | 114,718 | 110,593 | 1,147.18 | 1,105.93 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 936,693 | 29,271.66 | 8,509,386 | 101,487 | 97,241 | 3,171.47 | 3,038.78 |
| append-log | stable | 100 | len | 1 / call | 1 | 847,880 | 847,880 | 8,311,760 | 12,658 | 8,533 | 12,658 | 8,533 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 848,947 | 848,947 | 8,333,894 | 12,656 | 8,531 | 12,656 | 8,531 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 1,754,059 | 17,540.59 | 11,740,118 | 840,918 | 754,591 | 8,409.18 | 7,545.91 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 1,208,628 | 12,086.28 | 9,051,256 | 371,291 | 287,591 | 3,712.91 | 2,875.91 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 1,179,938 | 36,873.06 | 8,993,876 | 342,601 | 258,901 | 10,706.28 | 8,090.66 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 926,211 | 926,211 | 8,486,422 | 88,874 | 5,174 | 88,874 | 5,174 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 1,169,757 | 1,169,757 | 8,973,514 | 332,420 | 248,720 | 332,420 | 248,720 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 847,495 | 847,495 | 8,322,990 | 12,365 | 8,119 | 12,365 | 8,119 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 956,322 | 29,885.06 | 8,540,644 | 100,094 | 95,849 | 3,127.94 | 2,995.28 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 937,023 | 117,127.88 | 8,502,046 | 96,029 | 91,783 | 12,003.62 | 11,472.88 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 1,010,825 | 1,010,825 | 8,645,650 | 178,406 | 95,013 | 178,406 | 95,013 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 2,709,092 | 169.32 | 44,044,184 | 388,745 | 305,352 | 24.30 | 19.08 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 917,919 | 917,919 | 8,457,838 | 86,413 | 3,426 | 86,413 | 3,426 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 846,999 | 846,999 | 8,329,998 | 12,260 | 8,179 | 12,260 | 8,179 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 943,962 | 9,439.62 | 8,525,924 | 118,964 | 114,735 | 1,189.64 | 1,147.35 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 932,058 | 9,320.58 | 8,502,116 | 107,060 | 102,831 | 1,070.60 | 1,028.31 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 927,821 | 14,497.20 | 8,493,642 | 102,823 | 98,598 | 1,606.61 | 1,540.59 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 838,456 | 838,456 | 8,324,912 | 13,693 | 9,612 | 13,693 | 9,612 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 928,270 | 18,565.40 | 8,504,540 | 103,507 | 99,403 | 2,070.14 | 1,988.06 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 837,360 | 837,360 | 8,320,720 | 12,622 | 8,541 | 12,622 | 8,541 |
| blob | retained | 100 | finish | 1 / call | 1 | 999,590 | 999,590 | 8,621,180 | 168,084 | 85,097 | 168,084 | 85,097 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 910,205 | 910,205 | 8,442,410 | 86,377 | 3,390 | 86,377 | 3,390 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 837,241 | 837,241 | 8,300,482 | 12,526 | 8,445 | 12,526 | 8,445 |
| blob | retained | 100 | len | 1 / call | 1 | 837,154 | 837,154 | 8,290,308 | 12,534 | 8,453 | 12,534 | 8,453 |
| blob | retained | 100 | populate | 100 / byte | 1 | 1,239,604 | 12,396.04 | 9,325,208 | 390,814 | 304,622 | 3,908.14 | 3,046.22 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 926,213 | 57,888.31 | 8,482,426 | 102,309 | 98,205 | 6,394.31 | 6,137.81 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 836,745 | 836,745 | 8,303,490 | 12,841 | 8,760 | 12,841 | 8,760 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 926,678 | 14,479.34 | 8,483,356 | 102,774 | 98,549 | 1,605.84 | 1,539.83 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 927,109 | 9,271.09 | 8,484,218 | 103,205 | 99,101 | 1,032.05 | 991.01 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 926,591 | 18,531.82 | 8,483,182 | 102,687 | 98,583 | 2,053.74 | 1,971.66 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 837,945 | 837,945 | 8,319,890 | 13,298 | 9,338 | 13,298 | 9,338 |
| blob | retained | 100 | stats | 1 / call | 1 | 839,389 | 839,389 | 8,298,778 | 12,459 | 8,378 | 12,459 | 8,378 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 1,168,630 | 1,168,630 | 8,961,260 | 336,211 | 252,429 | 336,211 | 252,429 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 2,865,568 | 179.10 | 44,357,136 | 545,221 | 461,439 | 34.08 | 28.84 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 918,925 | 918,925 | 8,459,850 | 87,419 | 4,043 | 87,419 | 4,043 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 847,980 | 847,980 | 8,331,960 | 12,963 | 8,647 | 12,963 | 8,647 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 941,805 | 9,418.05 | 8,521,610 | 116,807 | 112,090 | 1,168.07 | 1,120.90 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 929,901 | 9,299.01 | 8,497,802 | 104,903 | 100,186 | 1,049.03 | 1,001.86 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 925,705 | 14,464.14 | 8,489,410 | 100,707 | 96,115 | 1,573.55 | 1,501.80 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 839,487 | 839,487 | 8,326,974 | 14,724 | 10,276 | 14,724 | 10,276 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 926,168 | 18,523.36 | 8,500,336 | 101,405 | 96,813 | 2,028.10 | 1,936.26 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 838,405 | 838,405 | 8,322,810 | 13,389 | 9,073 | 13,389 | 9,073 |
| blob | stable | 100 | finish | 1 / call | 1 | 1,000,562 | 1,000,562 | 8,623,124 | 169,056 | 85,680 | 169,056 | 85,680 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 911,211 | 911,211 | 8,444,422 | 87,383 | 4,007 | 87,383 | 4,007 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 838,286 | 838,286 | 8,302,572 | 13,293 | 8,977 | 13,293 | 8,977 |
| blob | stable | 100 | len | 1 / call | 1 | 838,199 | 838,199 | 8,292,398 | 13,301 | 8,985 | 13,301 | 8,985 |
| blob | stable | 100 | populate | 100 / byte | 1 | 1,224,655 | 12,246.55 | 9,295,310 | 375,865 | 289,284 | 3,758.65 | 2,892.84 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 924,114 | 57,757.12 | 8,478,228 | 100,210 | 95,514 | 6,263.12 | 5,969.62 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 837,779 | 837,779 | 8,305,558 | 13,875 | 9,312 | 13,875 | 9,312 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 924,565 | 14,446.33 | 8,479,130 | 100,661 | 95,954 | 1,572.83 | 1,499.28 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 925,010 | 9,250.10 | 8,480,020 | 101,106 | 96,410 | 1,011.06 | 964.10 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 924,492 | 18,489.84 | 8,478,984 | 100,588 | 95,892 | 2,011.76 | 1,917.84 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 839,231 | 839,231 | 8,322,462 | 14,463 | 10,032 | 14,463 | 10,032 |
| blob | stable | 100 | stats | 1 / call | 1 | 840,434 | 840,434 | 8,300,868 | 13,226 | 8,910 | 13,226 | 8,910 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 847,428 | 847,428 | 8,320,856 | 12,346 | 8,311 | 12,346 | 8,311 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 1,002,890 | 1,002,890 | 8,625,780 | 168,714 | 85,372 | 168,714 | 85,372 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 1,041,381 | 32,543.16 | 9,222,762 | 182,496 | 178,207 | 5,703 | 5,568.97 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 934,948 | 934,948 | 8,511,896 | 98,276 | 94,097 | 98,276 | 94,097 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 1,028,841 | 32,151.28 | 9,197,682 | 169,956 | 165,667 | 5,311.12 | 5,177.09 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 13,410,503 | 3,274.05 | 98,987,006 | 9,472,050 | 9,467,620 | 2,312.51 | 2,311.43 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 934,564 | 934,564 | 8,511,128 | 97,892 | 93,713 | 97,892 | 93,713 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 1,008,275 | 31,508.59 | 9,152,550 | 169,634 | 85,896 | 5,301.06 | 2,684.25 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 1,172,307 | 36,634.59 | 9,480,614 | 333,666 | 249,928 | 10,427.06 | 7,810.25 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 850,684 | 850,684 | 8,319,368 | 12,495 | 8,460 | 12,495 | 8,460 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 999,880 | 999,880 | 8,637,760 | 176,300 | 92,562 | 176,300 | 92,562 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 930,296 | 930,296 | 8,498,592 | 93,662 | 9,924 | 93,662 | 9,924 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 1,012,922 | 1,012,922 | 8,663,844 | 176,288 | 92,550 | 176,288 | 92,550 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 835,331 | 835,331 | 8,296,662 | 12,341 | 8,306 | 12,341 | 8,306 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 847,423 | 847,423 | 8,320,846 | 12,341 | 8,306 | 12,341 | 8,306 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 1,089,405 | 1,089,405 | 8,806,810 | 253,425 | 168,608 | 253,425 | 168,608 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 1,647,114 | 16,471.14 | 11,526,228 | 733,226 | 647,070 | 7,332.26 | 6,470.70 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 1,089,540 | 1,089,540 | 8,811,080 | 253,522 | 168,705 | 253,522 | 168,705 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 848,711 | 848,711 | 8,323,422 | 13,351 | 8,960 | 13,351 | 8,960 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 1,003,942 | 1,003,942 | 8,627,884 | 169,766 | 86,035 | 169,766 | 86,035 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 1,033,729 | 32,304.03 | 9,207,458 | 174,593 | 170,058 | 5,456.03 | 5,314.31 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 933,323 | 933,323 | 8,508,646 | 96,373 | 91,838 | 96,373 | 91,838 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 1,021,189 | 31,912.16 | 9,182,378 | 162,053 | 157,518 | 5,064.16 | 4,922.44 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 12,708,496 | 3,102.66 | 97,582,992 | 8,770,043 | 8,765,136 | 2,141.12 | 2,139.93 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 932,939 | 932,939 | 8,507,878 | 95,989 | 91,454 | 95,989 | 91,454 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 1,081,440 | 33,795 | 9,298,880 | 242,521 | 158,556 | 7,578.78 | 4,954.88 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 1,314,592 | 41,081 | 9,765,184 | 475,673 | 391,708 | 14,864.78 | 12,240.88 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 851,759 | 851,759 | 8,321,518 | 13,399 | 9,008 | 13,399 | 9,008 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 1,158,006 | 1,158,006 | 8,954,012 | 334,148 | 250,183 | 334,148 | 250,183 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 1,008,762 | 1,008,762 | 8,655,524 | 171,850 | 87,885 | 171,850 | 87,885 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 1,171,048 | 1,171,048 | 8,980,096 | 334,136 | 250,171 | 334,136 | 250,171 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 836,614 | 836,614 | 8,299,228 | 13,346 | 8,955 | 13,346 | 8,955 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 848,706 | 848,706 | 8,323,412 | 13,346 | 8,955 | 13,346 | 8,955 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 1,234,692 | 1,234,692 | 9,097,384 | 398,476 | 313,439 | 398,476 | 313,439 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 1,746,819 | 17,468.19 | 11,725,638 | 832,931 | 746,376 | 8,329.31 | 7,463.76 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 1,234,827 | 1,234,827 | 9,101,654 | 398,573 | 313,536 | 398,573 | 313,536 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 1,013,054 | 10,130.54 | 8,646,108 | 180,359 | 96,568 | 1,803.59 | 965.68 |
| cell | retained | 100 | get | 100 / byte | 1 | 931,238 | 9,312.38 | 8,478,476 | 99,467 | 95,153 | 994.67 | 951.53 |
| cell | retained | 100 | populate | 1 / set | 1 | 1,039,716 | 1,039,716 | 8,727,432 | 193,473 | 107,301 | 193,473 | 107,301 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 1,030,588 | 1,030,588 | 9,015,176 | 181,876 | 98,085 | 181,876 | 98,085 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 1,025,023 | 1,025,023 | 8,874,046 | 181,031 | 97,240 | 181,031 | 97,240 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 1,007,230 | 1,007,230 | 8,630,460 | 176,308 | 92,913 | 176,308 | 92,913 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 1,025,811 | 1,025,811 | 8,997,622 | 178,017 | 94,226 | 178,017 | 94,226 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 1,019,716 | 1,019,716 | 8,855,432 | 176,916 | 93,125 | 176,916 | 93,125 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 1,014,815 | 1,014,815 | 8,745,630 | 177,477 | 93,686 | 177,477 | 93,686 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 1,172,476 | 11,724.76 | 8,964,952 | 339,503 | 255,375 | 3,395.03 | 2,553.75 |
| cell | stable | 100 | get | 100 / byte | 1 | 930,266 | 9,302.66 | 8,476,532 | 98,228 | 93,594 | 982.28 | 935.94 |
| cell | stable | 100 | populate | 1 / set | 1 | 1,194,377 | 1,194,377 | 9,036,754 | 348,134 | 261,448 | 348,134 | 261,448 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 1,189,730 | 1,189,730 | 9,333,460 | 340,859 | 256,585 | 340,859 | 256,585 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 1,184,552 | 1,184,552 | 9,193,104 | 340,545 | 256,381 | 340,545 | 256,381 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 1,168,670 | 1,168,670 | 8,953,340 | 337,748 | 253,995 | 337,748 | 253,995 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 1,183,565 | 1,183,565 | 9,313,130 | 335,771 | 251,497 | 335,771 | 251,497 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 1,177,502 | 1,177,502 | 9,171,004 | 334,702 | 250,428 | 334,702 | 250,428 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 1,172,706 | 1,172,706 | 9,061,412 | 335,368 | 251,094 | 335,368 | 251,094 |
| deque | retained | 100 | back | 1 / entry | 1 | 928,464 | 928,464 | 8,474,928 | 93,459 | 89,544 | 93,459 | 89,544 |
| deque | retained | 100 | front | 1 / entry | 1 | 928,457 | 928,457 | 8,476,914 | 93,433 | 89,518 | 93,433 | 89,518 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,027,939 | 32,123.09 | 9,185,878 | 169,140 | 165,105 | 5,285.62 | 5,159.53 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 930,544 | 930,544 | 8,493,088 | 93,968 | 90,053 | 93,968 | 90,053 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 848,366 | 848,366 | 8,328,732 | 12,251 | 8,336 | 12,251 | 8,336 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 847,109 | 847,109 | 8,320,218 | 12,028 | 8,113 | 12,028 | 8,113 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 943,673 | 18,503.39 | 8,529,346 | 107,002 | 103,087 | 2,098.08 | 2,021.31 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 953,549 | 9,535.49 | 8,549,098 | 116,878 | 112,963 | 1,168.78 | 1,129.63 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 943,666 | 18,503.25 | 8,529,332 | 106,995 | 103,080 | 2,097.94 | 2,021.18 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 953,542 | 9,535.42 | 8,549,084 | 116,871 | 112,956 | 1,168.71 | 1,129.56 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 945,230 | 18,533.92 | 8,534,460 | 107,024 | 103,109 | 2,098.51 | 2,021.75 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 954,645 | 9,546.45 | 8,553,290 | 116,900 | 112,985 | 1,169 | 1,129.85 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 928,154 | 928,154 | 8,484,308 | 93,024 | 89,109 | 93,024 | 89,109 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,125 | 29,285.16 | 8,502,250 | 101,995 | 98,080 | 3,187.34 | 3,065 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 949,583 | 9,495.83 | 8,517,166 | 115,427 | 111,512 | 1,154.27 | 1,115.12 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 935,797 | 29,243.66 | 8,489,594 | 101,641 | 97,726 | 3,176.28 | 3,053.94 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 955,762 | 29,867.56 | 8,549,524 | 98,980 | 94,945 | 3,093.12 | 2,967.03 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 929,875 | 929,875 | 8,497,750 | 93,801 | 89,886 | 93,801 | 89,886 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 930,529 | 930,529 | 8,499,058 | 93,728 | 89,813 | 93,728 | 89,813 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 950,846 | 9,508.46 | 8,529,692 | 114,867 | 110,952 | 1,148.67 | 1,109.52 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 936,540 | 29,266.88 | 8,509,080 | 101,334 | 97,419 | 3,166.69 | 3,044.34 |
| deque | retained | 100 | len | 1 / call | 1 | 847,021 | 847,021 | 8,310,042 | 12,035 | 8,120 | 12,035 | 8,120 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 1,173,225 | 36,663.28 | 8,972,450 | 318,305 | 234,894 | 9,947.03 | 7,340.44 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 1,006,571 | 1,006,571 | 8,639,142 | 171,490 | 88,079 | 171,490 | 88,079 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 1,190,139 | 37,191.84 | 9,008,278 | 334,047 | 250,636 | 10,438.97 | 7,832.38 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 1,008,001 | 1,008,001 | 8,644,002 | 172,022 | 88,611 | 172,022 | 88,611 |
| deque | retained | 100 | populate | 100 / entry | 1 | 1,574,573 | 15,745.73 | 11,381,146 | 726,320 | 640,408 | 7,263.20 | 6,404.08 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 1,172,022 | 36,625.69 | 9,486,044 | 333,778 | 250,367 | 10,430.56 | 7,823.97 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 1,008,922 | 1,008,922 | 8,661,844 | 171,565 | 88,154 | 171,565 | 88,154 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 1,187,760 | 37,117.50 | 9,519,520 | 349,497 | 266,086 | 10,921.78 | 8,315.19 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 1,009,445 | 1,009,445 | 8,664,890 | 172,069 | 88,658 | 172,069 | 88,658 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 928,652 | 928,652 | 8,485,304 | 93,522 | 89,607 | 93,522 | 89,607 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 955,549 | 29,860.91 | 8,539,098 | 99,321 | 95,286 | 3,103.78 | 2,977.69 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 936,849 | 117,106.12 | 8,501,698 | 95,869 | 91,954 | 11,983.62 | 11,494.25 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 1,053,292 | 10,532.92 | 8,744,584 | 217,218 | 133,807 | 2,172.18 | 1,338.07 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 1,019,641 | 31,863.78 | 8,677,282 | 183,567 | 100,156 | 5,736.47 | 3,129.88 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 1,007,647 | 1,007,647 | 8,653,294 | 171,573 | 88,162 | 171,573 | 88,162 |
| deque | stable | 100 | back | 1 / entry | 1 | 929,306 | 929,306 | 8,476,612 | 94,065 | 89,940 | 94,065 | 89,940 |
| deque | stable | 100 | front | 1 / entry | 1 | 929,299 | 929,299 | 8,478,598 | 94,039 | 89,914 | 94,039 | 89,914 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,026,471 | 32,077.22 | 9,182,942 | 167,672 | 163,306 | 5,239.75 | 5,103.31 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 931,298 | 931,298 | 8,494,596 | 94,486 | 90,361 | 94,486 | 90,361 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 849,198 | 849,198 | 8,330,396 | 12,847 | 8,722 | 12,847 | 8,722 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 847,941 | 847,941 | 8,321,882 | 12,624 | 8,499 | 12,624 | 8,499 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 943,985 | 18,509.51 | 8,529,970 | 107,078 | 102,953 | 2,099.57 | 2,018.69 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 953,685 | 9,536.85 | 8,549,370 | 116,778 | 112,653 | 1,167.78 | 1,126.53 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 943,978 | 18,509.37 | 8,529,956 | 107,071 | 102,946 | 2,099.43 | 2,018.55 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 953,678 | 9,536.78 | 8,549,356 | 116,771 | 112,646 | 1,167.71 | 1,126.46 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 945,542 | 18,540.04 | 8,535,084 | 107,100 | 102,975 | 2,100 | 2,019.12 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 954,781 | 9,547.81 | 8,553,562 | 116,800 | 112,675 | 1,168 | 1,126.75 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 928,682 | 928,682 | 8,485,364 | 93,552 | 89,306 | 93,552 | 89,306 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,309 | 29,290.91 | 8,502,618 | 102,179 | 97,933 | 3,193.09 | 3,060.41 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 949,503 | 9,495.03 | 8,517,006 | 115,347 | 111,101 | 1,153.47 | 1,111.01 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 936,069 | 29,252.16 | 8,490,138 | 101,913 | 97,667 | 3,184.78 | 3,052.09 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 957,278 | 29,914.94 | 8,552,556 | 100,496 | 96,251 | 3,140.50 | 3,007.84 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 930,531 | 930,531 | 8,499,062 | 94,221 | 90,096 | 94,221 | 90,096 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 930,747 | 930,747 | 8,499,494 | 94,067 | 89,821 | 94,067 | 89,821 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 950,982 | 9,509.82 | 8,529,964 | 114,767 | 110,642 | 1,147.67 | 1,106.42 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 936,724 | 29,272.62 | 8,509,448 | 101,518 | 97,272 | 3,172.44 | 3,039.75 |
| deque | stable | 100 | len | 1 / call | 1 | 847,853 | 847,853 | 8,311,706 | 12,631 | 8,506 | 12,631 | 8,506 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 1,330,941 | 41,591.91 | 9,287,882 | 476,021 | 392,252 | 14,875.66 | 12,257.88 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 1,087,677 | 1,087,677 | 8,801,354 | 252,360 | 168,712 | 252,360 | 168,712 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 1,344,662 | 42,020.69 | 9,317,324 | 488,570 | 404,801 | 15,267.81 | 12,650.03 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 1,169,004 | 1,169,004 | 8,966,008 | 332,789 | 249,141 | 332,789 | 249,141 |
| deque | stable | 100 | populate | 100 / entry | 1 | 1,671,348 | 16,713.48 | 11,574,696 | 823,095 | 736,825 | 8,230.95 | 7,368.25 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 1,316,926 | 41,153.94 | 9,775,852 | 478,682 | 394,913 | 14,958.81 | 12,341.03 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 1,169,408 | 1,169,408 | 8,982,816 | 332,051 | 248,282 | 332,051 | 248,282 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 1,329,471 | 41,545.97 | 9,802,942 | 491,208 | 407,439 | 15,350.25 | 12,732.47 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 1,169,828 | 1,169,828 | 8,985,656 | 332,452 | 248,683 | 332,452 | 248,683 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 929,180 | 929,180 | 8,486,360 | 94,050 | 89,804 | 94,050 | 89,804 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 957,065 | 29,908.28 | 8,542,130 | 100,837 | 96,592 | 3,151.16 | 3,018.50 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 937,767 | 117,220.88 | 8,503,534 | 96,773 | 92,527 | 12,096.62 | 11,565.88 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 1,207,783 | 12,077.83 | 9,053,566 | 371,473 | 287,825 | 3,714.73 | 2,878.25 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 1,178,863 | 36,839.47 | 8,995,726 | 342,553 | 258,905 | 10,704.78 | 8,090.78 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 1,168,552 | 1,168,552 | 8,975,104 | 332,242 | 248,594 | 332,242 | 248,594 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 941,872 | 941,872 | 8,499,744 | 106,885 | 102,706 | 106,885 | 102,706 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 1,071,221 | 1,071,221 | 8,758,442 | 236,234 | 232,055 | 236,234 | 232,055 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 1,071,273 | 1,071,273 | 8,758,546 | 236,286 | 232,107 | 236,286 | 232,107 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 948,182 | 948,182 | 8,512,364 | 113,195 | 109,016 | 113,195 | 109,016 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 1,317,853 | 13,178.53 | 9,255,706 | 482,828 | 399,090 | 4,828.28 | 3,990.90 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,057,716 | 33,053.62 | 8,735,432 | 222,691 | 138,953 | 6,959.09 | 4,342.28 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 936,566 | 936,566 | 8,523,132 | 98,302 | 94,123 | 98,302 | 94,123 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 936,418 | 936,418 | 8,522,836 | 98,154 | 93,975 | 98,154 | 93,975 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 1,070,971 | 10,709.71 | 8,773,942 | 235,802 | 231,623 | 2,358.02 | 2,316.23 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,072,507 | 10,725.07 | 8,781,014 | 237,300 | 233,121 | 2,373 | 2,331.21 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 1,013,843 | 1,013,843 | 8,661,686 | 177,247 | 93,509 | 177,247 | 93,509 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 930,308 | 930,308 | 8,494,616 | 94,173 | 10,435 | 94,173 | 10,435 |
| hash-map | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,014,781 | 1,014,781 | 8,679,562 | 176,517 | 92,779 | 176,517 | 92,779 |
| hash-map | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,093,155 | 68,322.19 | 9,076,310 | 256,035 | 172,297 | 16,002.19 | 10,768.56 |
| hash-map | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,179,014 | 36,844.19 | 9,506,028 | 339,863 | 256,125 | 10,620.72 | 8,003.91 |
| hash-map | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,030,914 | 257,728.50 | 8,759,828 | 192,209 | 108,471 | 48,052.25 | 27,117.75 |
| hash-map | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,353,034 | 21,141.16 | 10,366,068 | 510,238 | 426,500 | 7,972.47 | 6,664.06 |
| hash-map | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,202,854 | 37,589.19 | 9,553,708 | 363,703 | 279,965 | 11,365.72 | 8,748.91 |
| hash-map | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 1,016,094 | 1,016,094 | 8,682,188 | 177,830 | 94,092 | 177,830 | 94,092 |
| hash-map | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 1,116,179 | 69,761.19 | 9,122,358 | 279,059 | 195,321 | 17,441.19 | 12,207.56 |
| hash-map | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 1,226,028 | 38,313.38 | 9,600,056 | 386,877 | 303,139 | 12,089.91 | 9,473.09 |
| hash-map | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 1,036,454 | 259,113.50 | 8,770,908 | 197,749 | 114,011 | 49,437.25 | 28,502.75 |
| hash-map | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 1,450,662 | 22,666.59 | 10,561,324 | 607,866 | 524,128 | 9,497.91 | 8,189.50 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,201,700 | 37,553.12 | 9,539,400 | 363,059 | 279,321 | 11,345.59 | 8,728.78 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 951,040 | 951,040 | 8,520,080 | 114,542 | 110,363 | 114,542 | 110,363 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 1,069,743 | 1,069,743 | 8,757,486 | 235,586 | 231,407 | 235,586 | 231,407 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 1,079,285 | 10,792.85 | 8,776,570 | 245,128 | 240,949 | 2,451.28 | 2,409.49 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 1,072,115 | 10,721.15 | 8,770,230 | 237,882 | 233,703 | 2,378.82 | 2,337.03 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 1,040,971 | 32,530.34 | 9,211,942 | 182,181 | 177,892 | 5,693.16 | 5,559.12 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 934,953 | 934,953 | 8,501,906 | 98,376 | 94,197 | 98,376 | 94,197 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 939,338 | 939,338 | 8,530,676 | 99,563 | 95,384 | 99,563 | 95,384 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 937,342 | 937,342 | 8,526,684 | 98,913 | 94,734 | 98,913 | 94,734 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 1,025,958 | 32,061.19 | 9,181,916 | 182,661 | 178,372 | 5,708.16 | 5,574.12 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 934,323 | 934,323 | 8,500,646 | 98,207 | 94,028 | 98,207 | 94,028 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 1,013,225 | 1,013,225 | 8,664,450 | 176,591 | 92,853 | 176,591 | 92,853 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,249,102 | 39,034.44 | 9,634,204 | 390,014 | 306,418 | 12,187.94 | 9,575.56 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 1,014,442 | 1,014,442 | 8,666,884 | 177,808 | 94,070 | 177,808 | 94,070 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,014,538 | 1,014,538 | 8,667,076 | 177,904 | 94,166 | 177,904 | 94,166 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 847,405 | 847,405 | 8,320,810 | 12,323 | 8,288 | 12,323 | 8,288 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 1,071,831 | 10,718.31 | 8,761,662 | 237,674 | 233,495 | 2,376.74 | 2,334.95 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,068,303 | 33,384.47 | 8,768,606 | 173,827 | 169,396 | 5,432.09 | 5,293.62 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 1,070,251 | 10,702.51 | 8,758,502 | 236,094 | 231,915 | 2,360.94 | 2,319.15 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 1,070,831 | 10,708.31 | 8,777,662 | 235,624 | 231,445 | 2,356.24 | 2,314.45 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 847,317 | 847,317 | 8,310,634 | 12,330 | 8,295 | 12,330 | 8,295 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 1,078,895 | 1,078,895 | 8,785,790 | 242,915 | 158,098 | 242,915 | 158,098 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,111,251 | 21,112.51 | 12,454,502 | 1,262,254 | 1,175,991 | 12,622.54 | 11,759.91 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 1,011,691 | 1,011,691 | 8,655,382 | 175,963 | 92,225 | 175,963 | 92,225 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 1,012,908 | 1,012,908 | 8,657,816 | 177,180 | 93,442 | 177,180 | 93,442 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,021,732 | 1,021,732 | 8,681,464 | 185,098 | 101,360 | 185,098 | 101,360 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 933,973 | 933,973 | 8,505,946 | 97,339 | 13,601 | 97,339 | 13,601 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 1,013,909 | 1,013,909 | 8,667,818 | 177,256 | 93,518 | 177,256 | 93,518 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 930,383 | 930,383 | 8,500,766 | 94,191 | 10,453 | 94,191 | 10,453 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 845,859 | 845,859 | 8,315,718 | 11,645 | 7,610 | 11,645 | 7,610 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 1,013,240 | 1,013,240 | 8,660,480 | 176,644 | 92,906 | 176,644 | 92,906 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 1,013,990 | 1,013,990 | 8,661,980 | 177,855 | 94,117 | 177,855 | 94,117 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 1,021,654 | 1,021,654 | 8,677,308 | 185,058 | 101,320 | 185,058 | 101,320 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 933,430 | 933,430 | 8,500,860 | 97,295 | 13,557 | 97,295 | 13,557 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,202,071 | 37,564.72 | 9,548,142 | 362,958 | 279,220 | 11,342.44 | 8,725.62 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,071,710 | 10,717.10 | 8,769,420 | 237,477 | 233,298 | 2,374.77 | 2,332.98 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 1,070,482 | 10,704.82 | 8,774,964 | 235,294 | 231,115 | 2,352.94 | 2,311.15 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 1,013,892 | 1,013,892 | 8,665,784 | 177,258 | 93,520 | 177,258 | 93,520 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 1,015,101 | 1,015,101 | 8,668,202 | 178,467 | 94,729 | 178,467 | 94,729 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 1,071,487 | 10,714.87 | 8,764,974 | 237,292 | 233,113 | 2,372.92 | 2,331.13 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,071,930 | 10,719.30 | 8,783,860 | 236,685 | 232,506 | 2,366.85 | 2,325.06 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 942,942 | 942,942 | 8,501,884 | 107,939 | 103,173 | 107,939 | 103,173 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 1,085,738 | 1,085,738 | 8,787,476 | 250,735 | 245,969 | 250,735 | 245,969 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 1,085,790 | 1,085,790 | 8,787,580 | 250,787 | 246,021 | 250,787 | 246,021 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 950,135 | 950,135 | 8,516,270 | 115,132 | 110,366 | 115,132 | 110,366 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 1,310,205 | 13,102.05 | 9,240,410 | 474,902 | 390,938 | 4,749.02 | 3,909.38 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,219,664 | 38,114.50 | 9,059,328 | 384,361 | 300,397 | 12,011.28 | 9,387.41 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 938,773 | 938,773 | 8,527,546 | 100,493 | 95,727 | 100,493 | 95,727 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 938,625 | 938,625 | 8,527,250 | 100,345 | 95,579 | 100,345 | 95,579 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 1,085,487 | 10,854.87 | 8,802,974 | 250,318 | 245,662 | 2,503.18 | 2,456.62 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,087,023 | 10,870.23 | 8,810,046 | 251,816 | 247,160 | 2,518.16 | 2,471.60 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 1,175,332 | 1,175,332 | 8,984,664 | 338,458 | 254,494 | 338,458 | 254,494 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 1,012,137 | 1,012,137 | 8,658,274 | 175,724 | 91,760 | 175,724 | 91,760 |
| hash-map | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,176,270 | 1,176,270 | 9,002,540 | 337,728 | 253,764 | 337,728 | 253,764 |
| hash-map | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,274,519 | 79,657.44 | 9,439,038 | 437,121 | 353,157 | 27,320.06 | 22,072.31 |
| hash-map | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,381,578 | 43,174.31 | 9,911,156 | 542,149 | 458,185 | 16,942.16 | 14,318.28 |
| hash-map | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,196,378 | 299,094.50 | 9,090,756 | 357,395 | 273,431 | 89,348.75 | 68,357.75 |
| hash-map | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,597,998 | 24,968.72 | 10,855,996 | 754,924 | 670,960 | 11,795.69 | 10,483.75 |
| hash-map | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,400,522 | 43,766.31 | 9,949,044 | 561,093 | 477,129 | 17,534.16 | 14,910.28 |
| hash-map | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 1,177,277 | 1,177,277 | 9,004,554 | 338,735 | 254,771 | 338,735 | 254,771 |
| hash-map | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 1,292,647 | 80,790.44 | 9,475,294 | 455,249 | 371,285 | 28,453.06 | 23,205.31 |
| hash-map | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 1,419,226 | 44,350.81 | 9,986,452 | 579,797 | 495,833 | 18,118.66 | 15,494.78 |
| hash-map | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 1,200,694 | 300,173.50 | 9,099,388 | 361,711 | 277,747 | 90,427.75 | 69,436.75 |
| hash-map | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 1,676,894 | 26,201.47 | 11,013,788 | 833,820 | 749,856 | 13,028.44 | 11,716.50 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,399,368 | 43,730.25 | 9,934,736 | 560,449 | 476,485 | 17,514.03 | 14,890.16 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 952,339 | 952,339 | 8,522,678 | 116,031 | 111,386 | 116,031 | 111,386 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 1,084,259 | 1,084,259 | 8,786,518 | 250,102 | 245,446 | 250,102 | 245,446 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 1,093,801 | 10,938.01 | 8,805,602 | 259,644 | 254,988 | 2,596.44 | 2,549.88 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 1,086,631 | 10,866.31 | 8,799,262 | 252,398 | 247,742 | 2,523.98 | 2,477.42 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 1,094,339 | 34,198.09 | 9,318,678 | 235,549 | 230,783 | 7,360.91 | 7,211.97 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 937,160 | 937,160 | 8,506,320 | 100,567 | 95,801 | 100,567 | 95,801 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 940,891 | 940,891 | 8,533,782 | 101,306 | 96,661 | 101,306 | 96,661 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 939,092 | 939,092 | 8,530,184 | 100,878 | 96,112 | 100,878 | 96,112 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 1,079,326 | 33,728.94 | 9,288,652 | 236,029 | 231,263 | 7,375.91 | 7,226.97 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 936,530 | 936,530 | 8,505,060 | 100,398 | 95,632 | 100,398 | 95,632 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,174,714 | 1,174,714 | 8,987,428 | 337,802 | 253,838 | 337,802 | 253,838 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,441,131 | 45,035.34 | 10,018,262 | 582,033 | 498,058 | 18,188.53 | 15,564.31 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 1,175,625 | 1,175,625 | 8,989,250 | 338,713 | 254,749 | 338,713 | 254,749 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,175,721 | 1,175,721 | 8,989,442 | 338,809 | 254,845 | 338,809 | 254,845 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 848,688 | 848,688 | 8,323,376 | 13,328 | 8,937 | 13,328 | 8,937 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 1,086,347 | 10,863.47 | 8,790,694 | 252,190 | 247,534 | 2,521.90 | 2,475.34 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,072,787 | 33,524.59 | 8,777,574 | 178,066 | 173,279 | 5,564.56 | 5,414.97 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 1,084,767 | 10,847.67 | 8,787,534 | 250,610 | 245,954 | 2,506.10 | 2,459.54 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 1,085,347 | 10,853.47 | 8,806,694 | 250,140 | 245,484 | 2,501.40 | 2,454.84 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 848,600 | 848,600 | 8,313,200 | 13,335 | 8,944 | 13,335 | 8,944 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 1,233,083 | 1,233,083 | 9,094,166 | 396,867 | 311,830 | 396,867 | 311,830 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,149,536 | 21,495.36 | 12,531,072 | 1,300,539 | 1,213,809 | 13,005.39 | 12,138.09 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 1,172,923 | 1,172,923 | 8,977,846 | 337,195 | 253,068 | 337,195 | 253,068 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 1,173,834 | 1,173,834 | 8,979,668 | 338,106 | 253,979 | 338,106 | 253,979 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,183,187 | 1,183,187 | 9,004,374 | 346,275 | 262,311 | 346,275 | 262,311 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 1,016,076 | 1,016,076 | 8,670,152 | 179,164 | 95,200 | 179,164 | 95,200 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 1,175,398 | 1,175,398 | 8,990,796 | 338,467 | 254,503 | 338,467 | 254,503 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 1,012,212 | 1,012,212 | 8,664,424 | 175,742 | 91,778 | 175,742 | 91,778 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 846,854 | 846,854 | 8,317,708 | 12,640 | 8,117 | 12,640 | 8,117 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 1,174,729 | 1,174,729 | 8,983,458 | 337,855 | 253,891 | 337,855 | 253,891 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 1,175,173 | 1,175,173 | 8,984,346 | 338,760 | 254,796 | 338,760 | 254,796 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 1,183,109 | 1,183,109 | 9,000,218 | 346,235 | 262,271 | 346,235 | 262,271 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 1,015,533 | 1,015,533 | 8,665,066 | 179,120 | 95,156 | 179,120 | 95,156 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,399,739 | 43,741.84 | 9,943,478 | 560,348 | 476,384 | 17,510.88 | 14,887 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,086,226 | 10,862.26 | 8,798,452 | 251,993 | 247,337 | 2,519.93 | 2,473.37 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 1,084,998 | 10,849.98 | 8,803,996 | 249,810 | 245,154 | 2,498.10 | 2,451.54 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 1,175,381 | 1,175,381 | 8,988,762 | 338,469 | 254,505 | 338,469 | 254,505 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 1,176,284 | 1,176,284 | 8,990,568 | 339,372 | 255,408 | 339,372 | 255,408 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 1,086,003 | 10,860.03 | 8,794,006 | 251,808 | 247,152 | 2,518.08 | 2,471.52 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,086,446 | 10,864.46 | 8,812,892 | 251,201 | 246,545 | 2,512.01 | 2,465.45 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 941,816 | 941,816 | 8,499,632 | 106,829 | 102,650 | 106,829 | 102,650 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 1,063,063 | 1,063,063 | 8,742,126 | 228,076 | 223,897 | 228,076 | 223,897 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 1,063,105 | 1,063,105 | 8,742,210 | 228,118 | 223,939 | 228,118 | 223,939 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 947,790 | 947,790 | 8,511,580 | 112,803 | 108,624 | 112,803 | 108,624 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 1,317,877 | 13,178.77 | 9,255,754 | 482,852 | 399,114 | 4,828.52 | 3,991.14 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 1,057,740 | 33,054.38 | 8,735,480 | 222,715 | 138,977 | 6,959.84 | 4,343.03 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 1,038,482 | 32,452.56 | 9,216,964 | 179,597 | 175,308 | 5,612.41 | 5,478.38 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 934,994 | 934,994 | 8,511,988 | 98,322 | 94,143 | 98,322 | 94,143 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 1,039,634 | 32,488.56 | 9,219,268 | 180,749 | 176,460 | 5,648.41 | 5,514.38 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 934,846 | 934,846 | 8,511,692 | 98,174 | 93,995 | 98,174 | 93,995 |
| hash-set | retained | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 932,140 | 932,140 | 8,514,280 | 93,876 | 10,138 | 93,876 | 10,138 |
| hash-set | retained | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 970,107 | 60,631.69 | 8,830,214 | 132,987 | 49,249 | 8,311.69 | 3,078.06 |
| hash-set | retained | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,013,663 | 31,676.97 | 9,175,326 | 174,512 | 90,774 | 5,453.50 | 2,836.69 |
| hash-set | retained | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 940,278 | 235,069.50 | 8,578,556 | 101,573 | 17,835 | 25,393.25 | 4,458.75 |
| hash-set | retained | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,101,706 | 17,214.16 | 9,863,412 | 258,910 | 175,172 | 4,045.47 | 2,737.06 |
| hash-set | retained | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,151,887 | 35,996.47 | 9,451,774 | 312,736 | 228,998 | 9,773 | 7,156.19 |
| hash-set | retained | 100 | extend_batch_new1 | 1 / entries | 1 | 1,015,602 | 1,015,602 | 8,681,204 | 177,338 | 93,600 | 177,338 | 93,600 |
| hash-set | retained | 100 | extend_batch_new16 | 16 / entries | 1 | 1,107,515 | 69,219.69 | 9,105,030 | 270,395 | 186,657 | 16,899.69 | 11,666.06 |
| hash-set | retained | 100 | extend_batch_new32 | 32 / entries | 1 | 1,209,445 | 37,795.16 | 9,566,890 | 370,294 | 286,556 | 11,571.69 | 8,954.88 |
| hash-set | retained | 100 | extend_batch_new4 | 4 / entries | 1 | 1,034,414 | 258,603.50 | 8,766,828 | 195,709 | 111,971 | 48,927.25 | 27,992.75 |
| hash-set | retained | 100 | extend_batch_new64 | 64 / entries | 1 | 1,416,870 | 22,138.59 | 10,493,740 | 574,074 | 490,336 | 8,969.91 | 7,661.50 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,151,242 | 35,976.31 | 9,438,484 | 312,601 | 228,863 | 9,768.78 | 7,151.97 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 947,814 | 947,814 | 8,513,628 | 112,808 | 108,629 | 112,808 | 108,629 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 1,062,671 | 1,062,671 | 8,743,342 | 228,126 | 223,947 | 228,126 | 223,947 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 1,061,519 | 10,615.19 | 8,741,038 | 227,362 | 223,183 | 2,273.62 | 2,231.83 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 1,062,478 | 10,624.78 | 8,750,956 | 228,245 | 224,066 | 2,282.45 | 2,240.66 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 934,943 | 934,943 | 8,501,886 | 98,366 | 94,187 | 98,366 | 94,187 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 934,308 | 934,308 | 8,500,616 | 98,192 | 94,013 | 98,192 | 94,013 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 930,594 | 930,594 | 8,499,188 | 93,960 | 10,222 | 93,960 | 10,222 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,233,182 | 38,536.94 | 9,602,364 | 374,094 | 290,498 | 11,690.44 | 9,078.06 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 1,013,960 | 1,013,960 | 8,665,920 | 177,326 | 93,588 | 177,326 | 93,588 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,014,056 | 1,014,056 | 8,666,112 | 177,422 | 93,684 | 177,422 | 93,684 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 847,407 | 847,407 | 8,320,814 | 12,325 | 8,290 | 12,325 | 8,290 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 1,062,347 | 10,623.47 | 8,742,694 | 228,190 | 224,011 | 2,281.90 | 2,240.11 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,007,049 | 31,470.28 | 8,646,098 | 150,793 | 146,363 | 4,712.28 | 4,573.84 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 847,321 | 847,321 | 8,310,642 | 12,334 | 8,299 | 12,334 | 8,299 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 1,078,919 | 1,078,919 | 8,785,838 | 242,939 | 158,122 | 242,939 | 158,122 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,135,973 | 21,359.73 | 12,503,946 | 1,222,085 | 1,135,929 | 12,220.85 | 11,359.29 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,021,709 | 1,021,709 | 8,681,418 | 185,075 | 101,337 | 185,075 | 101,337 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 933,946 | 933,946 | 8,505,892 | 97,312 | 13,574 | 97,312 | 13,574 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 845,879 | 845,879 | 8,315,758 | 11,665 | 7,630 | 11,665 | 7,630 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 1,024,096 | 1,024,096 | 8,682,192 | 187,500 | 103,762 | 187,500 | 103,762 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 929,705 | 929,705 | 8,493,410 | 93,570 | 9,832 | 93,570 | 9,832 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,151,703 | 35,990.72 | 9,447,406 | 312,590 | 228,852 | 9,768.44 | 7,151.62 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 1,061,433 | 10,614.33 | 8,748,866 | 227,200 | 223,021 | 2,272 | 2,230.21 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 942,886 | 942,886 | 8,501,772 | 107,883 | 103,117 | 107,883 | 103,117 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 1,077,580 | 1,077,580 | 8,771,160 | 242,577 | 237,811 | 242,577 | 237,811 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 1,077,622 | 1,077,622 | 8,771,244 | 242,619 | 237,853 | 242,619 | 237,853 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 949,743 | 949,743 | 8,515,486 | 114,740 | 109,974 | 114,740 | 109,974 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 1,310,229 | 13,102.29 | 9,240,458 | 474,926 | 390,962 | 4,749.26 | 3,909.62 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 1,219,688 | 38,115.25 | 9,059,376 | 384,385 | 300,421 | 12,012.03 | 9,388.16 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 1,091,850 | 34,120.31 | 9,323,700 | 232,965 | 228,199 | 7,280.16 | 7,131.22 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 937,201 | 937,201 | 8,516,402 | 100,513 | 95,747 | 100,513 | 95,747 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 1,093,002 | 34,156.31 | 9,326,004 | 234,117 | 229,351 | 7,316.16 | 7,167.22 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 937,053 | 937,053 | 8,516,106 | 100,365 | 95,599 | 100,365 | 95,599 |
| hash-set | stable | 100 | extend_batch_duplicates1 | 1 / entries | 1 | 1,013,969 | 1,013,969 | 8,677,938 | 175,427 | 91,463 | 175,427 | 91,463 |
| hash-set | stable | 100 | extend_batch_duplicates16 | 16 / entries | 1 | 1,076,911 | 67,306.94 | 9,043,822 | 239,513 | 155,549 | 14,969.56 | 9,721.81 |
| hash-set | stable | 100 | extend_batch_duplicates32 | 32 / entries | 1 | 1,147,107 | 35,847.09 | 9,442,214 | 307,678 | 223,714 | 9,614.94 | 6,991.06 |
| hash-set | stable | 100 | extend_batch_duplicates4 | 4 / entries | 1 | 1,027,102 | 256,775.50 | 8,752,204 | 188,119 | 104,155 | 47,029.75 | 26,038.75 |
| hash-set | stable | 100 | extend_batch_duplicates64 | 64 / entries | 1 | 1,288,430 | 20,131.72 | 10,236,860 | 445,356 | 361,392 | 6,958.69 | 5,646.75 |
| hash-set | stable | 100 | extend_batch_mixed32 | 32 / entries | 1 | 1,354,995 | 42,343.59 | 9,857,990 | 515,566 | 431,602 | 16,111.44 | 13,487.56 |
| hash-set | stable | 100 | extend_batch_new1 | 1 / entries | 1 | 1,176,785 | 1,176,785 | 9,003,570 | 338,243 | 254,279 | 338,243 | 254,279 |
| hash-set | stable | 100 | extend_batch_new16 | 16 / entries | 1 | 1,283,983 | 80,248.94 | 9,457,966 | 446,585 | 362,621 | 27,911.56 | 22,663.81 |
| hash-set | stable | 100 | extend_batch_new32 | 32 / entries | 1 | 1,402,643 | 43,832.59 | 9,953,286 | 563,214 | 479,250 | 17,600.44 | 14,976.56 |
| hash-set | stable | 100 | extend_batch_new4 | 4 / entries | 1 | 1,198,654 | 299,663.50 | 9,095,308 | 359,671 | 275,707 | 89,917.75 | 68,926.75 |
| hash-set | stable | 100 | extend_batch_new64 | 64 / entries | 1 | 1,643,102 | 25,673.47 | 10,946,204 | 800,028 | 716,064 | 12,500.44 | 11,188.50 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,354,350 | 42,323.44 | 9,844,700 | 515,431 | 431,467 | 16,107.22 | 13,483.34 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 949,767 | 949,767 | 8,517,534 | 114,745 | 109,979 | 114,745 | 109,979 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 1,077,188 | 1,077,188 | 8,772,376 | 242,627 | 237,861 | 242,627 | 237,861 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 1,076,035 | 10,760.35 | 8,770,070 | 241,878 | 237,222 | 2,418.78 | 2,372.22 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 1,076,994 | 10,769.94 | 8,779,988 | 242,761 | 238,105 | 2,427.61 | 2,381.05 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 937,150 | 937,150 | 8,506,300 | 100,557 | 95,791 | 100,557 | 95,791 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 936,515 | 936,515 | 8,505,030 | 100,383 | 95,617 | 100,383 | 95,617 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,012,423 | 1,012,423 | 8,662,846 | 175,511 | 91,547 | 175,511 | 91,547 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,425,211 | 44,537.84 | 9,986,422 | 566,113 | 482,138 | 17,691.03 | 15,066.81 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 1,175,143 | 1,175,143 | 8,988,286 | 338,231 | 254,267 | 338,231 | 254,267 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 1,175,239 | 1,175,239 | 8,988,478 | 338,327 | 254,363 | 338,327 | 254,363 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 848,690 | 848,690 | 8,323,380 | 13,330 | 8,939 | 13,330 | 8,939 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 1,076,863 | 10,768.63 | 8,771,726 | 242,706 | 238,050 | 2,427.06 | 2,380.50 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,012,686 | 31,646.44 | 8,657,372 | 156,445 | 151,542 | 4,888.91 | 4,735.69 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 848,604 | 848,604 | 8,313,208 | 13,339 | 8,948 | 13,339 | 8,948 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 1,233,107 | 1,233,107 | 9,094,214 | 396,891 | 311,854 | 396,891 | 311,854 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,174,313 | 21,743.13 | 12,580,626 | 1,260,425 | 1,173,681 | 12,604.25 | 11,736.81 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,183,164 | 1,183,164 | 9,004,328 | 346,252 | 262,288 | 346,252 | 262,288 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 1,016,049 | 1,016,049 | 8,670,098 | 179,137 | 95,173 | 179,137 | 95,173 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 846,874 | 846,874 | 8,317,748 | 12,660 | 8,137 | 12,660 | 8,137 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 1,187,216 | 1,187,216 | 9,008,432 | 350,342 | 266,378 | 350,342 | 266,378 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 1,011,534 | 1,011,534 | 8,657,068 | 175,121 | 91,157 | 175,121 | 91,157 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 1,354,811 | 42,337.84 | 9,853,622 | 515,420 | 431,456 | 16,106.88 | 13,483 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 1,075,949 | 10,759.49 | 8,777,898 | 241,716 | 237,060 | 2,417.16 | 2,370.60 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 847,161 | 847,161 | 8,320,322 | 12,080 | 8,165 | 12,080 | 8,165 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 1,028,247 | 32,132.72 | 9,186,494 | 169,448 | 165,413 | 5,295.25 | 5,169.16 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 930,542 | 930,542 | 8,493,084 | 93,966 | 90,051 | 93,966 | 90,051 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 848,371 | 848,371 | 8,328,742 | 12,256 | 8,341 | 12,256 | 8,341 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 847,109 | 847,109 | 8,320,218 | 12,028 | 8,113 | 12,028 | 8,113 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 943,707 | 18,504.06 | 8,529,414 | 107,036 | 103,121 | 2,098.75 | 2,021.98 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 953,583 | 9,535.83 | 8,549,166 | 116,912 | 112,997 | 1,169.12 | 1,129.97 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 943,700 | 18,503.92 | 8,529,400 | 107,029 | 103,114 | 2,098.61 | 2,021.84 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 953,576 | 9,535.76 | 8,549,152 | 116,905 | 112,990 | 1,169.05 | 1,129.90 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 945,257 | 18,534.45 | 8,534,514 | 107,051 | 103,136 | 2,099.04 | 2,022.27 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 954,672 | 9,546.72 | 8,553,344 | 116,927 | 113,012 | 1,169.27 | 1,130.12 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 928,179 | 928,179 | 8,484,358 | 93,049 | 89,134 | 93,049 | 89,134 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 937,148 | 29,285.88 | 8,502,296 | 102,018 | 98,103 | 3,188.06 | 3,065.72 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 949,463 | 9,494.63 | 8,516,926 | 115,307 | 111,392 | 1,153.07 | 1,113.92 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 935,677 | 29,239.91 | 8,489,354 | 101,521 | 97,606 | 3,172.53 | 3,050.19 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 955,789 | 29,868.41 | 8,549,578 | 99,007 | 94,972 | 3,093.97 | 2,967.88 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 929,904 | 929,904 | 8,497,808 | 93,830 | 89,915 | 93,830 | 89,915 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 930,558 | 930,558 | 8,499,116 | 93,757 | 89,842 | 93,757 | 89,842 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 950,871 | 9,508.71 | 8,529,742 | 114,892 | 110,977 | 1,148.92 | 1,109.77 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 936,583 | 29,268.22 | 8,509,166 | 101,377 | 97,462 | 3,168.03 | 3,045.69 |
| history-ring | retained | 100 | len | 1 / call | 1 | 847,021 | 847,021 | 8,310,042 | 12,035 | 8,120 | 12,035 | 8,120 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 848,091 | 848,091 | 8,332,182 | 12,036 | 8,121 | 12,036 | 8,121 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 848,138 | 848,138 | 8,336,276 | 12,045 | 8,130 | 12,045 | 8,130 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 1,586,433 | 15,864.33 | 11,404,866 | 673,292 | 587,321 | 6,732.92 | 5,873.21 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 1,203,608 | 37,612.75 | 9,539,216 | 344,926 | 261,453 | 10,778.94 | 8,170.41 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 1,008,659 | 1,008,659 | 8,651,318 | 172,064 | 88,591 | 172,064 | 88,591 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 928,662 | 928,662 | 8,485,324 | 93,532 | 89,617 | 93,532 | 89,617 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 955,557 | 29,861.16 | 8,539,114 | 99,329 | 95,294 | 3,104.03 | 2,977.94 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 936,856 | 117,107 | 8,501,712 | 95,876 | 91,961 | 11,984.50 | 11,495.12 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 847,993 | 847,993 | 8,321,986 | 12,676 | 8,551 | 12,676 | 8,551 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 1,026,779 | 32,086.84 | 9,183,558 | 167,980 | 163,614 | 5,249.38 | 5,112.94 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 931,296 | 931,296 | 8,494,592 | 94,484 | 90,359 | 94,484 | 90,359 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 849,203 | 849,203 | 8,330,406 | 12,852 | 8,727 | 12,852 | 8,727 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 847,941 | 847,941 | 8,321,882 | 12,624 | 8,499 | 12,624 | 8,499 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 944,019 | 18,510.18 | 8,530,038 | 107,112 | 102,987 | 2,100.24 | 2,019.35 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 953,719 | 9,537.19 | 8,549,438 | 116,812 | 112,687 | 1,168.12 | 1,126.87 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 944,012 | 18,510.04 | 8,530,024 | 107,105 | 102,980 | 2,100.10 | 2,019.22 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 953,712 | 9,537.12 | 8,549,424 | 116,805 | 112,680 | 1,168.05 | 1,126.80 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 945,569 | 18,540.57 | 8,535,138 | 107,127 | 103,002 | 2,100.53 | 2,019.65 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 954,808 | 9,548.08 | 8,553,616 | 116,827 | 112,702 | 1,168.27 | 1,127.02 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 928,707 | 928,707 | 8,485,414 | 93,577 | 89,331 | 93,577 | 89,331 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 937,332 | 29,291.62 | 8,502,664 | 102,202 | 97,956 | 3,193.81 | 3,061.12 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 949,383 | 9,493.83 | 8,516,766 | 115,227 | 110,981 | 1,152.27 | 1,109.81 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 935,949 | 29,248.41 | 8,489,898 | 101,793 | 97,547 | 3,181.03 | 3,048.34 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 957,305 | 29,915.78 | 8,552,610 | 100,523 | 96,278 | 3,141.34 | 3,008.69 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 930,560 | 930,560 | 8,499,120 | 94,250 | 90,125 | 94,250 | 90,125 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 930,776 | 930,776 | 8,499,552 | 94,096 | 89,850 | 94,096 | 89,850 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 951,007 | 9,510.07 | 8,530,014 | 114,792 | 110,667 | 1,147.92 | 1,106.67 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 936,767 | 29,273.97 | 8,509,534 | 101,561 | 97,315 | 3,173.78 | 3,041.09 |
| history-ring | stable | 100 | len | 1 / call | 1 | 847,853 | 847,853 | 8,311,706 | 12,631 | 8,506 | 12,631 | 8,506 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 848,923 | 848,923 | 8,333,846 | 12,632 | 8,507 | 12,632 | 8,507 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 848,970 | 848,970 | 8,337,940 | 12,641 | 8,516 | 12,641 | 8,516 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 1,682,564 | 16,825.64 | 11,597,128 | 769,423 | 683,094 | 7,694.23 | 6,830.94 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 1,343,158 | 41,973.69 | 9,818,316 | 484,476 | 400,645 | 15,139.88 | 12,520.16 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 1,169,258 | 1,169,258 | 8,972,516 | 332,427 | 248,717 | 332,427 | 248,717 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 929,190 | 929,190 | 8,486,380 | 94,060 | 89,814 | 94,060 | 89,814 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 957,073 | 29,908.53 | 8,542,146 | 100,845 | 96,600 | 3,151.41 | 3,018.75 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 937,774 | 117,221.75 | 8,503,548 | 96,780 | 92,534 | 12,097.50 | 11,566.75 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 936,111 | 936,111 | 8,488,222 | 113,368 | 109,189 | 113,368 | 109,189 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 1,010,458 | 10,104.58 | 8,636,916 | 187,715 | 183,536 | 1,877.15 | 1,835.36 |
| map | retained | 100 | any_first | 1 / entries | 1 | 936,140 | 936,140 | 8,488,280 | 113,397 | 109,218 | 113,397 | 109,218 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 1,011,379 | 10,113.79 | 8,638,758 | 188,636 | 184,457 | 1,886.36 | 1,844.57 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,118,671 | 21,186.71 | 10,857,342 | 1,295,890 | 1,212,152 | 12,958.90 | 12,121.52 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 1,474,597 | 46,081.16 | 9,569,194 | 651,816 | 568,078 | 20,369.25 | 17,752.44 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 960,700 | 38,428 | 8,545,400 | 138,730 | 134,551 | 5,549.20 | 5,382.04 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 923,625 | 923,625 | 8,497,250 | 99,210 | 95,031 | 99,210 | 95,031 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 923,521 | 923,521 | 8,497,042 | 99,106 | 94,927 | 99,106 | 94,927 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,375,674 | 23,756.74 | 11,373,348 | 1,553,723 | 1,468,748 | 15,537.23 | 14,687.48 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,286,541 | 32,865.41 | 13,201,082 | 2,463,545 | 2,379,807 | 24,635.45 | 23,798.07 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 944,470 | 37,778.80 | 8,520,940 | 123,533 | 119,354 | 4,941.32 | 4,774.16 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 954,506 | 38,180.24 | 8,545,012 | 133,531 | 129,352 | 5,341.24 | 5,174.08 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 1,001,415 | 1,001,415 | 8,636,830 | 178,395 | 94,657 | 178,395 | 94,657 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 917,517 | 917,517 | 8,469,034 | 94,958 | 11,220 | 94,958 | 11,220 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,422,942 | 44,466.94 | 9,981,884 | 596,345 | 512,607 | 18,635.78 | 16,018.97 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,451,727 | 45,366.47 | 10,039,454 | 625,130 | 541,392 | 19,535.31 | 16,918.50 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,686,880 | 52,715 | 10,509,760 | 860,283 | 776,545 | 26,883.84 | 24,267.03 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,334,140 | 23,341.40 | 11,298,280 | 1,513,222 | 1,428,247 | 15,132.22 | 14,282.47 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,266,882 | 22,668.82 | 11,173,764 | 1,443,772 | 1,360,034 | 14,437.72 | 13,600.34 |
| map | retained | 100 | find_first | 1 / entries | 1 | 936,755 | 936,755 | 8,491,510 | 113,387 | 109,208 | 113,387 | 109,208 |
| map | retained | 100 | find_last | 100 / entries | 1 | 1,011,740 | 10,117.40 | 8,641,480 | 188,372 | 184,193 | 1,883.72 | 1,841.93 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 971,836 | 19,055.61 | 8,561,672 | 148,468 | 144,289 | 2,911.14 | 2,829.20 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 1,010,965 | 10,109.65 | 8,639,930 | 188,519 | 184,340 | 1,885.19 | 1,843.40 |
| map | retained | 100 | first | 1 / calls | 1 | 937,255 | 937,255 | 8,494,510 | 113,868 | 109,689 | 113,868 | 109,689 |
| map | retained | 100 | fold | 100 / entries | 1 | 1,018,542 | 10,185.42 | 8,655,084 | 196,629 | 192,450 | 1,966.29 | 1,924.50 |
| map | retained | 100 | for_each | 100 / entries | 1 | 1,010,778 | 10,107.78 | 8,647,556 | 188,789 | 184,610 | 1,887.89 | 1,846.10 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 3,172,721 | 31,727.21 | 12,973,442 | 2,351,822 | 2,266,616 | 23,518.22 | 22,666.16 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 1,071,484 | 33,483.88 | 9,272,968 | 223,326 | 219,037 | 6,978.94 | 6,844.91 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 922,675 | 922,675 | 8,477,350 | 99,674 | 95,495 | 99,674 | 95,495 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 924,569 | 924,569 | 8,501,138 | 99,529 | 95,350 | 99,529 | 95,350 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 923,152 | 923,152 | 8,498,304 | 99,034 | 94,855 | 99,034 | 94,855 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 921,711 | 921,711 | 8,475,422 | 99,171 | 94,992 | 99,171 | 94,992 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 1,007,700 | 1,007,700 | 8,653,400 | 184,642 | 100,904 | 184,642 | 100,904 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 1,009,350 | 1,009,350 | 8,656,700 | 186,292 | 102,554 | 186,292 | 102,554 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 835,227 | 835,227 | 8,296,454 | 12,389 | 8,354 | 12,389 | 8,354 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 954,597 | 38,183.88 | 8,537,194 | 133,698 | 129,519 | 5,347.92 | 5,180.76 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 1,012,460 | 10,124.60 | 8,642,920 | 190,547 | 186,368 | 1,905.47 | 1,863.68 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 955,391 | 29,855.97 | 8,528,782 | 133,478 | 129,299 | 4,171.19 | 4,040.59 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 959,597 | 29,987.41 | 8,555,194 | 138,622 | 134,443 | 4,331.94 | 4,201.34 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 1,021,366 | 10,213.66 | 8,668,732 | 199,377 | 195,198 | 1,993.77 | 1,951.98 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 964,380 | 30,136.88 | 8,554,760 | 142,391 | 138,212 | 4,449.72 | 4,319.12 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 980,136 | 9,801.36 | 8,578,272 | 158,223 | 154,044 | 1,582.23 | 1,540.44 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 943,728 | 29,491.50 | 8,505,456 | 121,815 | 117,636 | 3,806.72 | 3,676.12 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 952,283 | 38,091.32 | 8,558,566 | 128,679 | 124,500 | 5,147.16 | 4,980 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 948,404 | 37,936.16 | 8,542,808 | 124,876 | 120,697 | 4,995.04 | 4,827.88 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 986,309 | 9,863.09 | 8,598,618 | 164,320 | 160,141 | 1,643.20 | 1,601.41 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 950,261 | 29,695.66 | 8,526,522 | 128,272 | 124,093 | 4,008.50 | 3,877.91 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 945,537 | 37,821.48 | 8,527,074 | 124,562 | 120,383 | 4,982.48 | 4,815.32 |
| map | retained | 100 | last | 1 / calls | 1 | 939,646 | 939,646 | 8,497,292 | 116,278 | 112,099 | 116,278 | 112,099 |
| map | retained | 100 | len | 1 / calls | 1 | 835,130 | 835,130 | 8,286,260 | 12,387 | 8,352 | 12,387 | 8,352 |
| map | retained | 100 | new | 1 / calls | 1 | 1,062,488 | 1,062,488 | 8,756,976 | 241,551 | 156,734 | 241,551 | 156,734 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 1,035,780 | 1,035,780 | 8,699,560 | 213,426 | 129,688 | 213,426 | 129,688 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 1,029,764 | 1,029,764 | 8,685,528 | 206,320 | 122,582 | 206,320 | 122,582 |
| map | retained | 100 | populate | 100 / entry | 1 | 3,157,368 | 31,573.68 | 14,388,736 | 2,515,715 | 2,429,618 | 25,157.15 | 24,296.18 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 1,006,190 | 1,006,190 | 8,644,380 | 184,038 | 100,300 | 184,038 | 100,300 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 1,007,840 | 1,007,840 | 8,647,680 | 185,688 | 101,950 | 185,688 | 101,950 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 966,698 | 38,667.92 | 8,577,396 | 143,189 | 139,010 | 5,727.56 | 5,560.40 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 960,850 | 38,434 | 8,557,700 | 138,660 | 134,481 | 5,546.40 | 5,379.24 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 952,659 | 38,106.36 | 8,557,318 | 129,074 | 124,895 | 5,162.96 | 4,995.80 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 947,659 | 37,906.36 | 8,539,318 | 124,150 | 119,971 | 4,966 | 4,798.84 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 965,775 | 38,631 | 8,583,550 | 142,190 | 138,011 | 5,687.60 | 5,520.44 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 960,742 | 38,429.68 | 8,565,484 | 137,233 | 133,054 | 5,489.32 | 5,322.16 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 1,113,683 | 1,113,683 | 8,865,366 | 290,625 | 206,887 | 290,625 | 206,887 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 933,080 | 933,080 | 8,504,160 | 110,022 | 26,284 | 110,022 | 26,284 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 1,002,282 | 1,002,282 | 8,644,564 | 179,205 | 95,467 | 179,205 | 95,467 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 917,505 | 917,505 | 8,475,010 | 94,889 | 11,151 | 94,889 | 11,151 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,076,262 | 50,762.62 | 16,774,524 | 4,252,274 | 4,168,536 | 42,522.74 | 41,685.36 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 1,793,109 | 56,034.66 | 10,208,218 | 969,121 | 885,383 | 30,285.03 | 27,668.22 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 948,608 | 29,644 | 8,545,216 | 126,541 | 122,362 | 3,954.41 | 3,823.81 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 960,499 | 30,015.59 | 8,572,998 | 138,394 | 134,215 | 4,324.81 | 4,194.22 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 948,160 | 29,630 | 8,548,320 | 126,055 | 121,876 | 3,939.22 | 3,808.62 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 948,131 | 29,629.09 | 8,546,262 | 126,045 | 121,866 | 3,938.91 | 3,808.31 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 958,532 | 29,954.12 | 8,559,064 | 137,500 | 133,321 | 4,296.88 | 4,166.28 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 959,506 | 29,984.56 | 8,575,012 | 137,363 | 133,184 | 4,292.59 | 4,162 |
| map | retained | 100 | storage | 1 / calls | 1 | 833,679 | 833,679 | 8,291,358 | 11,709 | 7,674 | 11,709 | 7,674 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 1,008,098 | 1,008,098 | 8,650,196 | 185,078 | 101,340 | 185,078 | 101,340 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 1,008,902 | 1,008,902 | 8,651,804 | 186,343 | 102,605 | 186,343 | 102,605 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 1,116,264 | 1,116,264 | 8,878,528 | 291,281 | 207,543 | 291,281 | 207,543 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 934,057 | 934,057 | 8,514,114 | 109,996 | 26,258 | 109,996 | 26,258 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 1,114,056 | 1,114,056 | 8,862,112 | 291,036 | 207,298 | 291,036 | 207,298 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 932,580 | 932,580 | 8,499,160 | 110,021 | 26,283 | 110,021 | 26,283 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,687,825 | 52,744.53 | 10,519,650 | 860,237 | 776,499 | 26,882.41 | 24,265.59 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 1,110,684 | 11,106.84 | 8,847,368 | 288,695 | 284,516 | 2,886.95 | 2,845.16 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 987,111 | 30,847.22 | 8,600,222 | 165,122 | 160,943 | 5,160.06 | 5,029.47 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 944,010 | 37,760.40 | 8,522,020 | 123,054 | 118,875 | 4,922.16 | 4,755 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 955,190 | 38,207.60 | 8,536,380 | 133,201 | 129,022 | 5,328.04 | 5,160.88 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 1,002,299 | 1,002,299 | 8,642,598 | 179,241 | 95,503 | 179,241 | 95,503 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 1,012,891 | 1,012,891 | 8,663,782 | 189,833 | 106,095 | 189,833 | 106,095 |
| map | retained | 100 | values_full | 100 / entries | 1 | 1,011,564 | 10,115.64 | 8,645,128 | 189,613 | 185,434 | 1,896.13 | 1,854.34 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 954,835 | 29,838.59 | 8,531,670 | 132,884 | 128,705 | 4,152.62 | 4,022.03 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 954,071 | 38,162.84 | 8,548,142 | 133,058 | 128,879 | 5,322.32 | 5,155.16 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 943,416 | 943,416 | 8,502,832 | 120,658 | 115,882 | 120,658 | 115,882 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 1,020,523 | 10,205.23 | 8,657,046 | 197,765 | 192,989 | 1,977.65 | 1,929.89 |
| map | stable | 100 | any_first | 1 / entries | 1 | 943,445 | 943,445 | 8,502,890 | 120,687 | 115,911 | 120,687 | 115,911 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 1,021,444 | 10,214.44 | 8,658,888 | 198,686 | 193,910 | 1,986.86 | 1,939.10 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,296,267 | 22,962.67 | 11,212,534 | 1,473,208 | 1,389,485 | 14,732.08 | 13,894.85 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 1,657,132 | 51,785.38 | 9,934,264 | 834,073 | 750,350 | 26,064.78 | 23,448.44 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 968,031 | 38,721.24 | 8,560,062 | 146,061 | 141,405 | 5,842.44 | 5,656.20 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 851,018 | 851,018 | 8,352,036 | 26,588 | 21,812 | 26,588 | 21,812 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 850,914 | 850,914 | 8,351,828 | 26,484 | 21,708 | 26,484 | 21,708 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,336,003 | 23,360.03 | 11,294,006 | 1,514,052 | 1,428,746 | 15,140.52 | 14,287.46 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,603,343 | 36,033.43 | 13,834,686 | 2,780,468 | 2,696,603 | 27,804.68 | 26,966.03 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 952,631 | 38,105.24 | 8,537,262 | 131,694 | 127,038 | 5,267.76 | 5,081.52 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 961,783 | 38,471.32 | 8,559,566 | 140,808 | 136,152 | 5,632.32 | 5,446.08 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 1,168,502 | 1,168,502 | 8,971,004 | 345,204 | 261,481 | 345,204 | 261,481 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 924,824 | 924,824 | 8,483,648 | 101,987 | 18,264 | 101,987 | 18,264 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,705,673 | 53,302.28 | 10,547,346 | 878,798 | 795,075 | 27,462.44 | 24,846.09 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,736,591 | 54,268.47 | 10,609,182 | 909,716 | 825,993 | 28,428.62 | 25,812.28 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,962,640 | 61,332.50 | 11,061,280 | 1,135,765 | 1,052,042 | 35,492.66 | 32,876.31 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,393,411 | 23,934.11 | 11,416,822 | 1,572,493 | 1,487,187 | 15,724.93 | 14,871.87 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,360,336 | 23,603.36 | 11,360,672 | 1,537,347 | 1,453,482 | 15,373.47 | 14,534.82 |
| map | stable | 100 | find_first | 1 / entries | 1 | 944,060 | 944,060 | 8,506,120 | 120,677 | 115,901 | 120,677 | 115,901 |
| map | stable | 100 | find_last | 100 / entries | 1 | 1,021,805 | 10,218.05 | 8,661,610 | 198,422 | 193,646 | 1,984.22 | 1,936.46 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 980,521 | 19,225.90 | 8,579,042 | 157,138 | 152,362 | 3,081.14 | 2,987.49 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 1,021,030 | 10,210.30 | 8,660,060 | 198,569 | 193,793 | 1,985.69 | 1,937.93 |
| map | stable | 100 | first | 1 / calls | 1 | 944,560 | 944,560 | 8,509,120 | 121,158 | 116,382 | 121,158 | 116,382 |
| map | stable | 100 | fold | 100 / entries | 1 | 1,028,597 | 10,285.97 | 8,675,194 | 206,684 | 202,028 | 2,066.84 | 2,020.28 |
| map | stable | 100 | for_each | 100 / entries | 1 | 1,020,833 | 10,208.33 | 8,667,666 | 198,844 | 194,188 | 1,988.44 | 1,941.88 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 3,453,112 | 34,531.12 | 13,534,224 | 2,632,213 | 2,546,876 | 26,322.13 | 25,468.76 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 1,211,542 | 37,860.69 | 9,553,084 | 363,385 | 358,609 | 11,355.78 | 11,206.53 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 930,166 | 930,166 | 8,492,332 | 107,150 | 102,374 | 107,150 | 102,374 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 932,060 | 932,060 | 8,516,120 | 107,005 | 102,229 | 107,005 | 102,229 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 850,545 | 850,545 | 8,353,090 | 26,412 | 21,636 | 26,412 | 21,636 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 849,104 | 849,104 | 8,330,208 | 26,549 | 21,773 | 26,549 | 21,773 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 1,174,389 | 1,174,389 | 8,986,778 | 351,053 | 267,330 | 351,053 | 267,330 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 1,176,263 | 1,176,263 | 8,990,526 | 352,927 | 269,204 | 352,927 | 269,204 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 836,510 | 836,510 | 8,299,020 | 13,394 | 9,003 | 13,394 | 9,003 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 961,874 | 38,474.96 | 8,551,748 | 140,975 | 136,319 | 5,639 | 5,452.76 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 1,022,515 | 10,225.15 | 8,663,030 | 200,602 | 195,946 | 2,006.02 | 1,959.46 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 963,376 | 30,105.50 | 8,544,752 | 141,463 | 136,807 | 4,420.72 | 4,275.22 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 967,867 | 30,245.84 | 8,571,734 | 146,892 | 142,481 | 4,590.38 | 4,452.53 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 1,031,949 | 10,319.49 | 8,689,898 | 209,960 | 205,549 | 2,099.60 | 2,055.49 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 972,893 | 30,402.91 | 8,571,786 | 150,904 | 146,493 | 4,715.75 | 4,577.91 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 990,631 | 9,906.31 | 8,599,262 | 168,718 | 164,062 | 1,687.18 | 1,640.62 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 951,889 | 29,746.53 | 8,521,778 | 129,976 | 125,320 | 4,061.75 | 3,916.25 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 961,678 | 38,467.12 | 8,577,356 | 138,074 | 133,663 | 5,522.96 | 5,346.52 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 956,587 | 38,263.48 | 8,559,174 | 133,059 | 128,403 | 5,322.36 | 5,136.12 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 998,016 | 9,980.16 | 8,622,032 | 176,027 | 171,616 | 1,760.27 | 1,716.16 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 959,634 | 29,988.56 | 8,545,268 | 137,645 | 133,234 | 4,301.41 | 4,163.56 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 953,698 | 38,147.92 | 8,543,396 | 132,723 | 128,067 | 5,308.92 | 5,122.68 |
| map | stable | 100 | last | 1 / calls | 1 | 867,442 | 867,442 | 8,352,884 | 43,796 | 39,517 | 43,796 | 39,517 |
| map | stable | 100 | len | 1 / calls | 1 | 836,413 | 836,413 | 8,288,826 | 13,392 | 9,001 | 13,392 | 9,001 |
| map | stable | 100 | new | 1 / calls | 1 | 1,215,395 | 1,215,395 | 9,062,790 | 394,458 | 309,300 | 394,458 | 309,300 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 1,203,146 | 1,203,146 | 9,034,292 | 380,514 | 296,791 | 380,514 | 296,791 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 1,197,130 | 1,197,130 | 9,020,260 | 373,408 | 289,685 | 373,408 | 289,685 |
| map | stable | 100 | populate | 100 / entry | 1 | 3,348,685 | 33,486.85 | 14,771,370 | 2,707,032 | 2,620,683 | 27,070.32 | 26,206.83 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 1,172,591 | 1,172,591 | 8,977,182 | 350,439 | 266,564 | 350,439 | 266,564 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 1,174,465 | 1,174,465 | 8,980,930 | 352,313 | 268,438 | 352,313 | 268,438 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 978,543 | 39,141.72 | 8,601,086 | 155,034 | 150,623 | 6,201.36 | 6,024.92 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 971,483 | 38,859.32 | 8,578,966 | 149,293 | 144,637 | 5,971.72 | 5,785.48 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 961,136 | 38,445.44 | 8,574,272 | 137,551 | 133,140 | 5,502.04 | 5,325.60 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 955,820 | 38,232.80 | 8,555,640 | 132,311 | 127,655 | 5,292.44 | 5,106.20 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 976,702 | 39,068.08 | 8,605,404 | 153,117 | 148,706 | 6,124.68 | 5,948.24 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 971,353 | 38,854.12 | 8,586,706 | 147,844 | 143,188 | 5,913.76 | 5,727.52 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 1,284,559 | 1,284,559 | 9,207,118 | 461,223 | 377,500 | 461,223 | 377,500 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 940,875 | 940,875 | 8,519,750 | 117,539 | 33,816 | 117,539 | 33,816 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 1,169,063 | 1,169,063 | 8,978,126 | 345,708 | 261,985 | 345,708 | 261,985 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 924,812 | 924,812 | 8,489,624 | 101,918 | 18,195 | 101,918 | 18,195 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,549,169 | 55,491.69 | 17,720,338 | 4,725,302 | 4,641,427 | 47,253.02 | 46,414.27 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 2,024,403 | 63,262.59 | 10,670,806 | 1,200,536 | 1,116,661 | 37,516.75 | 34,895.66 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 957,290 | 29,915.31 | 8,562,580 | 135,223 | 130,812 | 4,225.72 | 4,087.88 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 968,769 | 30,274.03 | 8,589,538 | 146,664 | 142,253 | 4,583.25 | 4,445.41 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 956,842 | 29,901.31 | 8,565,684 | 134,737 | 130,326 | 4,210.53 | 4,072.69 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 956,813 | 29,900.41 | 8,563,626 | 134,727 | 130,316 | 4,210.22 | 4,072.38 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 966,802 | 30,212.56 | 8,575,604 | 145,770 | 141,359 | 4,555.31 | 4,417.47 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 967,776 | 30,243 | 8,591,552 | 145,633 | 141,222 | 4,551.03 | 4,413.19 |
| map | stable | 100 | storage | 1 / calls | 1 | 834,674 | 834,674 | 8,293,348 | 12,704 | 8,181 | 12,704 | 8,181 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 1,174,885 | 1,174,885 | 8,983,770 | 351,587 | 267,864 | 351,587 | 267,864 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 1,175,815 | 1,175,815 | 8,985,630 | 352,978 | 269,255 | 352,978 | 269,255 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 1,287,238 | 1,287,238 | 9,220,476 | 461,977 | 378,254 | 461,977 | 378,254 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 941,852 | 941,852 | 8,529,704 | 117,513 | 33,790 | 117,513 | 33,790 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 1,285,030 | 1,285,030 | 9,204,060 | 461,732 | 378,009 | 461,732 | 378,009 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 940,375 | 940,375 | 8,514,750 | 117,538 | 33,815 | 117,538 | 33,815 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,963,585 | 61,362.03 | 11,071,170 | 1,135,719 | 1,051,996 | 35,491.22 | 32,874.88 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 1,120,739 | 11,207.39 | 8,867,478 | 298,750 | 294,094 | 2,987.50 | 2,940.94 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 995,096 | 31,096.75 | 8,616,192 | 173,107 | 168,451 | 5,409.59 | 5,264.09 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 952,171 | 38,086.84 | 8,538,342 | 131,215 | 126,559 | 5,248.60 | 5,062.36 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 962,467 | 38,498.68 | 8,550,934 | 140,478 | 135,822 | 5,619.12 | 5,432.88 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 1,169,080 | 1,169,080 | 8,976,160 | 345,744 | 262,021 | 345,744 | 262,021 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 1,183,997 | 1,183,997 | 9,005,994 | 360,661 | 276,938 | 360,661 | 276,938 |
| map | stable | 100 | values_full | 100 / entries | 1 | 1,021,619 | 10,216.19 | 8,665,238 | 199,668 | 195,012 | 1,996.68 | 1,950.12 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 962,820 | 30,088.12 | 8,547,640 | 140,869 | 136,213 | 4,402.16 | 4,256.66 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 961,348 | 38,453.92 | 8,562,696 | 140,335 | 135,679 | 5,613.40 | 5,427.16 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 1,243,754 | 38,867.31 | 11,739,508 | 213,767 | 209,478 | 6,680.22 | 6,546.19 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 927,872 | 927,872 | 8,563,744 | 97,089 | 92,789 | 97,089 | 92,789 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 943,844 | 943,844 | 8,595,688 | 99,885 | 95,706 | 99,885 | 95,706 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,423,322 | 44,478.81 | 12,602,644 | 389,835 | 306,168 | 12,182.34 | 9,567.75 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 1,023,468 | 1,023,468 | 8,762,936 | 178,626 | 94,807 | 178,626 | 94,807 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 1,259,136 | 39,348 | 11,760,272 | 229,244 | 224,955 | 7,163.88 | 7,029.84 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 926,710 | 926,710 | 8,551,420 | 97,194 | 92,894 | 97,194 | 92,894 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 943,915 | 943,915 | 8,585,830 | 100,389 | 96,210 | 100,389 | 96,210 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 1,074,034 | 10,740.34 | 8,764,068 | 238,932 | 234,753 | 2,389.32 | 2,347.53 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 1,073,691 | 10,736.91 | 8,781,382 | 237,539 | 233,360 | 2,375.39 | 2,333.60 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,893,112 | 59,159.75 | 10,922,224 | 942,933 | 859,012 | 29,466.66 | 26,844.12 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 1,030,507 | 1,030,507 | 8,699,014 | 190,419 | 106,498 | 190,419 | 106,498 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 847,943 | 847,943 | 8,321,886 | 12,740 | 8,584 | 12,740 | 8,584 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 955,239 | 955,239 | 8,620,478 | 111,778 | 107,599 | 111,778 | 107,599 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 985,883 | 30,808.84 | 8,681,766 | 142,422 | 138,243 | 4,450.69 | 4,320.09 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 1,022,903 | 10,229.03 | 8,663,806 | 187,776 | 183,597 | 1,877.76 | 1,835.97 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 1,074,190 | 10,741.90 | 8,774,380 | 238,993 | 234,814 | 2,389.93 | 2,348.14 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 1,022,598 | 10,225.98 | 8,681,196 | 186,421 | 182,242 | 1,864.21 | 1,822.42 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 1,073,741 | 10,737.41 | 8,789,482 | 237,513 | 233,334 | 2,375.13 | 2,333.34 |
| node-store | retained | 100 | len | 1 / call | 1 | 847,857 | 847,857 | 8,311,714 | 12,749 | 8,593 | 12,749 | 8,593 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 3,926,694 | 39,266.94 | 16,085,388 | 2,791,857 | 2,705,505 | 27,918.57 | 27,055.05 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 3,613,254 | 112,914.19 | 16,474,508 | 2,583,064 | 2,499,397 | 80,720.75 | 78,106.16 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 948,606 | 948,606 | 8,601,212 | 118,572 | 34,753 | 118,572 | 34,753 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 1,174,355 | 1,174,355 | 9,052,710 | 330,772 | 246,953 | 330,772 | 246,953 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 953,184 | 953,184 | 8,606,368 | 110,609 | 106,430 | 110,609 | 106,430 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 1,193,438 | 1,193,438 | 9,086,876 | 252,426 | 248,130 | 252,426 | 248,130 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 1,205,755 | 1,205,755 | 9,111,510 | 249,977 | 245,681 | 249,977 | 245,681 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 1,053,514 | 10,535.14 | 8,737,028 | 216,935 | 212,756 | 2,169.35 | 2,127.56 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 1,095,340 | 10,953.40 | 8,820,680 | 258,761 | 254,582 | 2,587.61 | 2,545.82 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 1,186,433 | 1,186,433 | 8,990,866 | 239,081 | 234,785 | 239,081 | 234,785 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 843,938 | 843,938 | 8,305,876 | 9,781 | 5,625 | 9,781 | 5,625 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 1,381,349 | 43,167.16 | 12,014,698 | 351,111 | 346,832 | 10,972.22 | 10,838.50 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 856,844 | 856,844 | 8,421,688 | 26,061 | 21,650 | 26,061 | 21,650 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 870,072 | 870,072 | 8,448,144 | 26,113 | 21,702 | 26,113 | 21,702 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,716,336 | 53,635.50 | 13,188,672 | 682,849 | 599,055 | 21,339.03 | 18,720.47 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 1,189,765 | 1,189,765 | 9,095,530 | 344,923 | 260,977 | 344,923 | 260,977 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 1,399,867 | 43,745.84 | 12,041,734 | 369,724 | 365,445 | 11,553.88 | 11,420.16 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 855,682 | 855,682 | 8,409,364 | 26,166 | 21,755 | 26,166 | 21,755 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 870,241 | 870,241 | 8,438,482 | 26,715 | 22,304 | 26,715 | 22,304 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 1,085,139 | 10,851.39 | 8,786,278 | 250,031 | 245,620 | 2,500.31 | 2,456.20 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 1,084,796 | 10,847.96 | 8,803,592 | 248,638 | 244,227 | 2,486.38 | 2,442.27 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,184,910 | 68,278.44 | 11,505,820 | 1,234,380 | 1,150,070 | 38,574.38 | 35,939.69 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 1,197,674 | 1,197,674 | 9,033,348 | 357,331 | 273,141 | 357,331 | 273,141 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 848,467 | 848,467 | 8,322,934 | 13,118 | 8,873 | 13,118 | 8,873 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 881,965 | 881,965 | 8,473,930 | 38,504 | 34,093 | 38,504 | 34,093 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 993,874 | 31,058.56 | 8,697,748 | 150,413 | 146,002 | 4,700.41 | 4,562.56 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 1,032,964 | 10,329.64 | 8,683,928 | 197,837 | 193,426 | 1,978.37 | 1,934.26 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 1,085,295 | 10,852.95 | 8,796,590 | 250,092 | 245,681 | 2,500.92 | 2,456.81 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 1,032,659 | 10,326.59 | 8,701,318 | 196,482 | 192,071 | 1,964.82 | 1,920.71 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 1,084,846 | 10,848.46 | 8,811,692 | 248,612 | 244,201 | 2,486.12 | 2,442.01 |
| node-store | stable | 100 | len | 1 / call | 1 | 848,381 | 848,381 | 8,312,762 | 13,127 | 8,882 | 13,127 | 8,882 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 4,052,149 | 40,521.49 | 16,336,298 | 2,917,326 | 2,830,627 | 29,173.26 | 28,306.27 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,928,706 | 122,772.06 | 17,105,412 | 2,898,516 | 2,814,722 | 90,578.62 | 87,960.06 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 957,858 | 957,858 | 8,619,716 | 127,824 | 43,878 | 127,824 | 43,878 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 1,340,381 | 1,340,381 | 9,384,762 | 496,798 | 412,852 | 496,798 | 412,852 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 879,685 | 879,685 | 8,459,370 | 37,110 | 32,699 | 37,110 | 32,699 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 1,206,884 | 1,206,884 | 9,113,768 | 265,800 | 261,152 | 265,800 | 261,152 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 1,215,379 | 1,215,379 | 9,130,758 | 259,385 | 254,737 | 259,385 | 254,737 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 1,073,313 | 10,733.13 | 8,776,626 | 236,734 | 232,323 | 2,367.34 | 2,323.23 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 1,129,314 | 11,293.14 | 8,888,628 | 292,735 | 288,324 | 2,927.35 | 2,883.24 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 1,195,671 | 1,195,671 | 9,009,342 | 248,103 | 243,455 | 248,103 | 243,455 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 844,434 | 844,434 | 8,306,868 | 10,277 | 5,900 | 10,277 | 5,900 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 6,896,473 | 68,964.73 | 20,412,946 | 6,061,448 | 5,977,710 | 60,614.48 | 59,777.10 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 3,107,379 | 97,105.59 | 12,834,758 | 2,272,354 | 2,189,012 | 71,011.06 | 68,406.62 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 932,432 | 932,432 | 8,514,864 | 94,168 | 90,133 | 94,168 | 90,133 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 931,699 | 931,699 | 8,513,398 | 93,435 | 89,400 | 93,435 | 89,400 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 948,037 | 316,012.33 | 8,560,074 | 98,017 | 94,102 | 32,672.33 | 31,367.33 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 1,039,116 | 1,039,116 | 8,882,232 | 184,234 | 179,923 | 184,234 | 179,923 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 1,377,317 | 52,973.73 | 9,418,634 | 410,129 | 405,619 | 15,774.19 | 15,600.73 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 1,340,530 | 67,026.50 | 9,477,060 | 388,737 | 384,313 | 19,436.85 | 19,215.65 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 1,257,957 | 83,863.80 | 9,225,914 | 334,756 | 330,231 | 22,317.07 | 22,015.40 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 1,269,875 | 12,698.75 | 9,171,750 | 434,706 | 430,671 | 4,347.06 | 4,306.71 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 1,191,532 | 11,915.32 | 9,019,064 | 356,325 | 352,290 | 3,563.25 | 3,522.90 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 1,172,494 | 1,172,494 | 8,978,988 | 335,898 | 252,556 | 335,898 | 252,556 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 1,031,949 | 1,031,949 | 8,683,898 | 195,452 | 191,417 | 195,452 | 191,417 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 1,110,768 | 34,711.50 | 9,351,536 | 252,104 | 248,069 | 7,878.25 | 7,752.16 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 930,771 | 930,771 | 8,493,542 | 94,194 | 90,159 | 94,194 | 90,159 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 990,955 | 30,967.34 | 9,111,910 | 147,784 | 143,749 | 4,618.25 | 4,492.16 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 929,550 | 929,550 | 8,491,100 | 93,434 | 89,399 | 93,434 | 89,399 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 1,170,441 | 1,170,441 | 8,978,882 | 333,807 | 250,465 | 333,807 | 250,465 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 2,379,744 | 74,367 | 11,895,488 | 1,520,761 | 1,437,419 | 47,523.78 | 44,919.34 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 1,211,873 | 1,211,873 | 9,061,746 | 375,239 | 291,897 | 375,239 | 291,897 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 847,476 | 847,476 | 8,320,952 | 12,394 | 8,359 | 12,394 | 8,359 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 1,273,504 | 12,735.04 | 9,165,008 | 439,347 | 435,312 | 4,393.47 | 4,353.12 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 1,105,272 | 34,539.75 | 8,828,544 | 271,115 | 267,080 | 8,472.34 | 8,346.25 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 1,269,141 | 12,691.41 | 9,156,282 | 434,984 | 430,949 | 4,349.84 | 4,309.49 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 1,267,672 | 12,676.72 | 9,171,344 | 432,465 | 428,430 | 4,324.65 | 4,284.30 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 1,028,406 | 1,028,406 | 8,674,812 | 191,807 | 187,772 | 191,807 | 187,772 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 847,368 | 847,368 | 8,310,736 | 12,381 | 8,346 | 12,381 | 8,346 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 936,742 | 936,742 | 8,539,484 | 95,842 | 91,807 | 95,842 | 91,807 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 931,671 | 931,671 | 8,529,342 | 93,098 | 89,063 | 93,098 | 89,063 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 1,075,095 | 1,075,095 | 8,778,190 | 239,115 | 154,298 | 239,115 | 154,298 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 1,172,125 | 36,628.91 | 8,962,250 | 279,255 | 275,220 | 8,726.72 | 8,600.62 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 1,202,007 | 50,083.62 | 9,040,014 | 319,756 | 315,721 | 13,323.17 | 13,155.04 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,907,605 | 39,076.05 | 16,047,210 | 3,058,610 | 2,972,454 | 30,586.10 | 29,724.54 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 1,393,120 | 13,931.20 | 9,432,240 | 555,852 | 551,817 | 5,558.52 | 5,518.17 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 966,982 | 966,982 | 8,557,964 | 131,153 | 127,118 | 131,153 | 127,118 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 1,212,183 | 37,880.72 | 9,060,366 | 317,045 | 313,010 | 9,907.66 | 9,781.56 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 1,168,908 | 1,168,908 | 8,969,816 | 333,180 | 249,838 | 333,180 | 249,838 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 1,210,340 | 1,210,340 | 9,052,680 | 374,612 | 291,270 | 374,612 | 291,270 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 1,192,410 | 47,696.40 | 9,030,820 | 355,033 | 350,998 | 14,201.32 | 14,039.92 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 1,237,445 | 49,497.80 | 9,110,890 | 356,608 | 352,573 | 14,264.32 | 14,102.92 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 1,203,501 | 1,203,501 | 9,045,002 | 366,867 | 283,525 | 366,867 | 283,525 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 1,005,958 | 1,005,958 | 8,649,916 | 169,324 | 85,982 | 169,324 | 85,982 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 845,929 | 845,929 | 8,315,858 | 11,715 | 7,680 | 11,715 | 7,680 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 1,172,481 | 1,172,481 | 8,978,962 | 335,885 | 252,543 | 335,885 | 252,543 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 1,212,702 | 1,212,702 | 9,059,404 | 376,567 | 293,225 | 376,567 | 293,225 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 1,205,544 | 1,205,544 | 9,045,088 | 368,948 | 285,606 | 368,948 | 285,606 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 1,004,714 | 1,004,714 | 8,643,428 | 168,579 | 85,237 | 168,579 | 85,237 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 1,270,063 | 12,700.63 | 9,166,126 | 435,830 | 431,795 | 4,358.30 | 4,317.95 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 1,267,337 | 12,673.37 | 9,168,674 | 432,149 | 428,114 | 4,321.49 | 4,281.14 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 1,190,880 | 11,908.80 | 9,003,760 | 356,685 | 352,650 | 3,566.85 | 3,526.50 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 1,190,494 | 11,904.94 | 9,020,988 | 355,249 | 351,214 | 3,552.49 | 3,512.14 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 7,368,166 | 73,681.66 | 21,356,332 | 6,532,889 | 6,449,041 | 65,328.89 | 64,490.41 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,275,295 | 102,352.97 | 13,170,590 | 2,440,018 | 2,356,429 | 76,250.56 | 73,638.41 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 859,145 | 859,145 | 8,368,290 | 20,603 | 16,468 | 20,603 | 16,468 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 858,258 | 858,258 | 8,366,516 | 19,716 | 15,581 | 19,716 | 15,581 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 950,186 | 316,728.67 | 8,564,372 | 100,020 | 95,654 | 33,340 | 31,884.67 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 962,845 | 962,845 | 8,729,690 | 107,793 | 103,294 | 107,793 | 103,294 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 1,392,710 | 53,565.77 | 9,449,420 | 426,266 | 421,416 | 16,394.85 | 16,208.31 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 1,353,482 | 67,674.10 | 9,502,964 | 401,391 | 396,420 | 20,069.55 | 19,821 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 1,269,270 | 84,618 | 9,248,540 | 345,829 | 340,759 | 23,055.27 | 22,717.27 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 1,235,999 | 12,359.99 | 9,103,998 | 400,830 | 396,563 | 4,008.30 | 3,965.63 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 1,133,256 | 11,332.56 | 8,902,512 | 298,049 | 293,782 | 2,980.49 | 2,937.82 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 1,181,155 | 1,181,155 | 8,996,310 | 344,307 | 260,718 | 344,307 | 260,718 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 878,930 | 878,930 | 8,377,860 | 42,121 | 37,865 | 42,121 | 37,865 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 1,109,821 | 34,681.91 | 9,349,642 | 250,780 | 246,645 | 7,836.88 | 7,707.66 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 857,484 | 857,484 | 8,346,968 | 20,629 | 16,494 | 20,629 | 16,494 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 1,065,080 | 33,283.75 | 9,260,160 | 221,532 | 217,397 | 6,922.88 | 6,793.66 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 856,109 | 856,109 | 8,344,218 | 19,715 | 15,580 | 19,715 | 15,580 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 1,176,746 | 1,176,746 | 8,991,492 | 339,860 | 256,271 | 339,860 | 256,271 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 2,421,268 | 75,664.62 | 11,978,536 | 1,562,547 | 1,478,837 | 48,829.59 | 46,213.66 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 1,214,204 | 1,214,204 | 9,066,408 | 377,318 | 293,729 | 377,318 | 293,729 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 848,759 | 848,759 | 8,323,518 | 13,399 | 9,008 | 13,399 | 9,008 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 1,239,628 | 12,396.28 | 9,097,256 | 405,471 | 401,204 | 4,054.71 | 4,012.04 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 1,044,332 | 32,635.38 | 8,706,664 | 210,175 | 205,908 | 6,567.97 | 6,434.62 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 1,235,265 | 12,352.65 | 9,088,530 | 401,108 | 396,841 | 4,011.08 | 3,968.41 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 1,233,796 | 12,337.96 | 9,103,592 | 398,589 | 394,322 | 3,985.89 | 3,943.22 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 874,996 | 874,996 | 8,367,992 | 38,204 | 34,069 | 38,204 | 34,069 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 848,651 | 848,651 | 8,313,302 | 13,386 | 8,995 | 13,386 | 8,995 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 863,543 | 863,543 | 8,393,086 | 22,329 | 18,194 | 22,329 | 18,194 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 857,942 | 857,942 | 8,381,884 | 19,369 | 15,102 | 19,369 | 15,102 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 1,235,820 | 1,235,820 | 9,099,640 | 399,604 | 314,567 | 399,604 | 314,567 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 1,103,148 | 34,473.38 | 8,824,296 | 209,738 | 205,241 | 6,554.31 | 6,413.78 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 1,131,942 | 47,164.25 | 8,899,884 | 249,228 | 244,720 | 10,384.50 | 10,196.67 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,951,183 | 39,511.83 | 16,134,366 | 3,102,188 | 3,015,780 | 31,021.88 | 30,157.80 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 1,335,109 | 13,351.09 | 9,316,218 | 497,841 | 493,574 | 4,978.41 | 4,935.74 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 893,608 | 893,608 | 8,411,216 | 57,779 | 53,512 | 57,779 | 53,512 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 1,141,548 | 35,673.38 | 8,919,096 | 245,560 | 241,095 | 7,673.75 | 7,534.22 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 1,174,974 | 1,174,974 | 8,981,948 | 339,246 | 255,536 | 339,246 | 255,536 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 1,212,432 | 1,212,432 | 9,056,864 | 376,704 | 292,994 | 376,704 | 292,994 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 1,123,454 | 44,938.16 | 8,892,908 | 286,077 | 281,810 | 11,443.08 | 11,272.40 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 1,167,779 | 46,711.16 | 8,971,558 | 286,710 | 282,334 | 11,468.40 | 11,293.36 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 1,210,773 | 1,210,773 | 9,059,546 | 373,887 | 290,298 | 373,887 | 290,298 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 932,270 | 932,270 | 8,502,540 | 95,384 | 11,795 | 95,384 | 11,795 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 846,924 | 846,924 | 8,317,848 | 12,710 | 8,187 | 12,710 | 8,187 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 1,181,142 | 1,181,142 | 8,996,284 | 344,294 | 260,705 | 344,294 | 260,705 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 1,217,235 | 1,217,235 | 9,068,470 | 380,848 | 297,259 | 380,848 | 297,259 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 1,215,172 | 1,215,172 | 9,064,344 | 378,324 | 294,735 | 378,324 | 294,735 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 931,026 | 931,026 | 8,496,052 | 94,639 | 11,050 | 94,639 | 11,050 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 1,236,187 | 12,361.87 | 9,098,374 | 401,954 | 397,687 | 4,019.54 | 3,976.87 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 1,233,461 | 12,334.61 | 9,100,922 | 398,273 | 394,006 | 3,982.73 | 3,940.06 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 1,132,604 | 11,326.04 | 8,887,208 | 298,409 | 294,142 | 2,984.09 | 2,941.42 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 1,132,218 | 11,322.18 | 8,904,436 | 296,973 | 292,706 | 2,969.73 | 2,927.06 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 2,427,030 | 75,844.69 | 11,990,060 | 1,567,943 | 1,484,232 | 48,998.22 | 46,382.25 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 1,149,553 | 1,149,553 | 8,937,106 | 312,927 | 229,064 | 312,927 | 229,064 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 1,030,848 | 1,030,848 | 8,699,696 | 194,222 | 110,359 | 194,222 | 110,359 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 847,919 | 847,919 | 8,321,838 | 12,571 | 8,536 | 12,571 | 8,536 |
| rtree | retained | 100 | len | 1 / call | 1 | 847,830 | 847,830 | 8,311,660 | 12,577 | 8,542 | 12,577 | 8,542 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,877,570 | 38,775.70 | 15,987,140 | 3,029,316 | 2,943,122 | 30,293.16 | 29,431.22 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,935,069 | 60,470.91 | 11,006,138 | 1,075,982 | 992,271 | 33,624.44 | 31,008.47 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 1,029,766 | 1,029,766 | 8,721,532 | 191,928 | 108,065 | 191,928 | 108,065 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 1,029,766 | 1,029,766 | 8,721,532 | 191,928 | 108,065 | 191,928 | 108,065 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 931,552 | 931,552 | 8,501,104 | 94,926 | 11,063 | 94,926 | 11,063 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 932,743 | 932,743 | 8,527,486 | 94,905 | 11,042 | 94,905 | 11,042 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 1,028,575 | 1,028,575 | 8,695,150 | 191,949 | 108,086 | 191,949 | 108,086 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 943,781 | 943,781 | 8,583,562 | 104,358 | 100,058 | 104,358 | 100,058 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 938,822 | 938,822 | 8,573,644 | 100,527 | 96,227 | 100,527 | 96,227 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 1,077,156 | 10,771.56 | 8,852,312 | 238,320 | 234,020 | 2,383.20 | 2,340.20 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 1,011,536 | 10,115.36 | 8,721,072 | 172,700 | 168,400 | 1,727 | 1,684 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 1,008,945 | 10,089.45 | 8,715,890 | 170,109 | 165,809 | 1,701.09 | 1,658.09 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 1,378,272 | 13,782.72 | 9,454,544 | 539,436 | 535,136 | 5,394.36 | 5,351.36 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 997,562 | 9,975.62 | 8,693,124 | 158,726 | 154,426 | 1,587.26 | 1,544.26 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 945,480 | 945,480 | 8,586,960 | 106,663 | 102,363 | 106,663 | 102,363 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 937,416 | 937,416 | 8,570,832 | 99,580 | 95,280 | 99,580 | 95,280 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 984,717 | 984,717 | 8,665,434 | 125,846 | 121,295 | 125,846 | 121,295 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 2,413,960 | 75,436.25 | 11,963,920 | 1,554,852 | 1,470,773 | 48,589.12 | 45,961.66 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 1,307,113 | 1,307,113 | 9,252,226 | 470,192 | 386,113 | 470,192 | 386,113 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 1,190,870 | 1,190,870 | 9,019,740 | 353,949 | 269,870 | 353,949 | 269,870 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 848,653 | 848,653 | 8,323,306 | 13,294 | 8,903 | 13,294 | 8,903 |
| rtree | stable | 100 | len | 1 / call | 1 | 848,564 | 848,564 | 8,313,128 | 13,300 | 8,909 | 13,300 | 8,909 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,012,626 | 40,126.26 | 16,257,252 | 3,164,372 | 3,077,700 | 31,643.72 | 30,777 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 2,106,839 | 65,838.72 | 11,349,678 | 1,247,731 | 1,163,652 | 38,991.59 | 36,364.12 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 1,190,211 | 1,190,211 | 9,042,422 | 352,078 | 267,999 | 352,078 | 267,999 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 1,190,211 | 1,190,211 | 9,042,422 | 352,078 | 267,999 | 352,078 | 267,999 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 931,648 | 931,648 | 8,501,296 | 94,727 | 10,648 | 94,727 | 10,648 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 932,839 | 932,839 | 8,527,678 | 94,706 | 10,627 | 94,706 | 10,627 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 1,189,020 | 1,189,020 | 9,016,040 | 352,099 | 268,020 | 352,099 | 268,020 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 944,379 | 944,379 | 8,584,758 | 104,821 | 100,165 | 104,821 | 100,165 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 858,586 | 858,586 | 8,413,172 | 20,291 | 15,635 | 20,291 | 15,635 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 1,102,719 | 11,027.19 | 8,903,438 | 263,748 | 259,213 | 2,637.48 | 2,592.13 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 1,030,423 | 10,304.23 | 8,758,846 | 191,452 | 186,917 | 1,914.52 | 1,869.17 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 1,026,873 | 10,268.73 | 8,751,746 | 187,902 | 183,367 | 1,879.02 | 1,833.67 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,458,384 | 14,583.84 | 9,614,768 | 619,413 | 614,878 | 6,194.13 | 6,148.78 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 1,013,270 | 10,132.70 | 8,724,540 | 174,299 | 169,764 | 1,742.99 | 1,697.64 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 946,957 | 946,957 | 8,589,914 | 108,005 | 103,470 | 108,005 | 103,470 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 856,552 | 856,552 | 8,409,104 | 18,716 | 14,060 | 18,716 | 14,060 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 990,447 | 990,447 | 8,676,894 | 131,576 | 126,680 | 131,576 | 126,680 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 944,288 | 944,288 | 8,504,576 | 109,180 | 105,001 | 109,180 | 105,001 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 995,518 | 9,955.18 | 8,607,036 | 160,410 | 156,231 | 1,604.10 | 1,562.31 |
| set | retained | 100 | any-first | 1 / keys | 1 | 944,270 | 944,270 | 8,504,540 | 109,162 | 104,983 | 109,162 | 104,983 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 995,498 | 9,954.98 | 8,606,996 | 160,390 | 156,211 | 1,603.90 | 1,562.11 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,931,723 | 19,317.23 | 10,483,446 | 1,096,546 | 1,012,798 | 10,965.46 | 10,127.98 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 1,400,982 | 43,780.69 | 9,421,964 | 565,836 | 482,088 | 17,682.38 | 15,065.25 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 922,476 | 922,476 | 8,464,952 | 87,330 | 3,988 | 87,330 | 3,988 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 1,065,396 | 33,293.62 | 9,270,792 | 206,511 | 202,222 | 6,453.47 | 6,319.44 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 1,063,232 | 33,226 | 9,266,464 | 204,347 | 200,058 | 6,385.84 | 6,251.81 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 2,055,401 | 20,554.01 | 10,732,802 | 1,221,206 | 1,136,231 | 12,212.06 | 11,362.31 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 2,842,456 | 28,424.56 | 12,312,912 | 2,019,600 | 1,935,862 | 20,196 | 19,358.62 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 1,723,682 | 17,236.82 | 10,077,364 | 892,842 | 807,878 | 8,928.42 | 8,078.78 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,398,628 | 23,986.28 | 11,437,256 | 1,575,658 | 1,491,920 | 15,756.58 | 14,919.20 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,370,171 | 42,817.84 | 9,876,342 | 531,409 | 447,661 | 16,606.53 | 13,989.41 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,707,150 | 53,348.44 | 10,550,300 | 868,388 | 784,640 | 27,137.12 | 24,520 |
| set | retained | 100 | find-first | 1 / keys | 1 | 944,255 | 944,255 | 8,506,510 | 109,128 | 104,949 | 109,128 | 104,949 |
| set | retained | 100 | find-last | 100 / keys | 1 | 995,198 | 9,951.98 | 8,608,396 | 160,071 | 155,892 | 1,600.71 | 1,558.92 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 994,825 | 9,948.25 | 8,607,650 | 160,159 | 155,980 | 1,601.59 | 1,559.80 |
| set | retained | 100 | first | 1 / call | 1 | 944,656 | 944,656 | 8,509,312 | 109,510 | 105,331 | 109,510 | 105,331 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 993,425 | 9,934.25 | 8,604,850 | 159,268 | 155,089 | 1,592.68 | 1,550.89 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 994,192 | 9,941.92 | 8,614,384 | 159,959 | 155,780 | 1,599.59 | 1,557.80 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 2,810,719 | 28,107.19 | 12,249,438 | 1,975,588 | 1,890,382 | 19,755.88 | 18,903.82 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 1,064,950 | 33,279.69 | 9,259,900 | 206,160 | 201,871 | 6,442.50 | 6,308.47 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 1,046,589 | 32,705.91 | 9,223,178 | 203,292 | 199,003 | 6,352.88 | 6,218.84 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,393,114 | 43,534.81 | 9,922,228 | 534,026 | 450,430 | 16,688.31 | 14,075.94 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,726,249 | 53,945.28 | 10,588,498 | 867,161 | 783,565 | 27,098.78 | 24,486.41 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 1,020,398 | 1,020,398 | 8,678,796 | 183,643 | 99,895 | 183,643 | 99,895 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 1,723,123 | 17,231.23 | 10,080,246 | 892,245 | 807,281 | 8,922.45 | 8,072.81 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,412,928 | 24,129.28 | 11,469,856 | 1,589,029 | 1,505,291 | 15,890.29 | 15,052.91 |
| set | retained | 100 | is-empty | 1 / call | 1 | 847,891 | 847,891 | 8,321,782 | 12,688 | 8,532 | 12,688 | 8,532 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 954,983 | 38,199.32 | 8,537,966 | 119,852 | 115,673 | 4,794.08 | 4,626.92 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 995,302 | 9,953.02 | 8,608,604 | 161,145 | 156,966 | 1,611.45 | 1,569.66 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 957,107 | 29,909.59 | 8,532,214 | 122,950 | 118,771 | 3,842.19 | 3,711.59 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 965,133 | 30,160.41 | 8,566,266 | 129,926 | 125,747 | 4,060.19 | 3,929.59 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 1,001,912 | 10,019.12 | 8,629,824 | 167,679 | 163,500 | 1,676.79 | 1,635 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 959,458 | 29,983.06 | 8,544,916 | 125,225 | 121,046 | 3,913.28 | 3,782.69 |
| set | retained | 100 | last | 1 / call | 1 | 948,100 | 948,100 | 8,514,200 | 112,973 | 108,794 | 112,973 | 108,794 |
| set | retained | 100 | len | 1 / call | 1 | 847,805 | 847,805 | 8,311,610 | 12,697 | 8,541 | 12,697 | 8,541 |
| set | retained | 100 | new-empty | 1 / call | 1 | 1,085,739 | 1,085,739 | 8,787,478 | 251,601 | 166,784 | 251,601 | 166,784 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 3,207,810 | 100,244.06 | 13,043,620 | 2,351,350 | 2,267,754 | 73,479.69 | 70,867.31 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 3,194,968 | 99,842.75 | 13,015,936 | 2,339,680 | 2,256,084 | 73,115 | 70,502.62 |
| set | retained | 100 | populate | 100 / entry | 1 | 2,626,806 | 26,268.06 | 13,485,612 | 1,778,552 | 1,692,463 | 17,785.52 | 16,924.63 |
| set | retained | 100 | range-empty | 1 / call | 1 | 943,227 | 943,227 | 8,506,454 | 109,051 | 104,872 | 109,051 | 104,872 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 970,423 | 30,325.72 | 8,576,846 | 134,657 | 130,478 | 4,208.03 | 4,077.44 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 977,392 | 30,543.50 | 8,598,784 | 140,034 | 135,855 | 4,376.06 | 4,245.47 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 971,494 | 30,359.19 | 8,586,988 | 134,136 | 129,957 | 4,191.75 | 4,061.16 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 977,374 | 30,542.94 | 8,606,748 | 139,940 | 135,761 | 4,373.12 | 4,242.53 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 844,730 | 844,730 | 8,317,460 | 9,599 | 5,443 | 9,599 | 5,443 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 1,548,211 | 48,381.59 | 10,232,422 | 689,123 | 605,527 | 21,535.09 | 18,922.72 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 3,228,094 | 100,877.94 | 13,592,188 | 2,369,006 | 2,285,410 | 74,031.44 | 71,419.06 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,296,863 | 42,968.63 | 15,215,726 | 3,461,239 | 3,377,491 | 34,612.39 | 33,774.91 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 1,532,156 | 47,879.88 | 10,196,312 | 688,599 | 605,003 | 21,518.72 | 18,906.34 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 3,236,660 | 101,145.62 | 13,605,320 | 2,377,610 | 2,294,014 | 74,300.31 | 71,687.94 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,370,472 | 42,827.25 | 9,884,944 | 531,238 | 447,490 | 16,601.19 | 13,984.06 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,707,451 | 53,357.84 | 10,558,902 | 868,217 | 784,469 | 27,131.78 | 24,514.66 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 1,071,454 | 10,714.54 | 8,768,908 | 237,221 | 233,042 | 2,372.21 | 2,330.42 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 956,380 | 29,886.88 | 8,538,760 | 122,147 | 117,968 | 3,817.09 | 3,686.50 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 959,242 | 29,976.31 | 8,552,484 | 124,054 | 119,875 | 3,876.69 | 3,746.09 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 2,469,855 | 24,698.55 | 11,559,710 | 1,639,110 | 1,554,146 | 16,391.10 | 15,541.46 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 5,401,863 | 27,009.31 | 24,071,726 | 3,754,117 | 3,586,662 | 18,770.58 | 17,933.31 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 951,366 | 951,366 | 8,518,732 | 116,258 | 111,847 | 116,258 | 111,847 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 1,006,382 | 10,063.82 | 8,628,764 | 171,274 | 166,863 | 1,712.74 | 1,668.63 |
| set | stable | 100 | any-first | 1 / keys | 1 | 951,348 | 951,348 | 8,518,696 | 116,240 | 111,829 | 116,240 | 111,829 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 1,006,362 | 10,063.62 | 8,628,724 | 171,254 | 166,843 | 1,712.54 | 1,668.43 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 2,125,802 | 21,258.02 | 10,871,604 | 1,290,656 | 1,206,781 | 12,906.56 | 12,067.81 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 1,588,551 | 49,642.22 | 9,797,102 | 753,405 | 669,530 | 23,543.91 | 20,922.81 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 923,626 | 923,626 | 8,467,252 | 88,480 | 4,749 | 88,480 | 4,749 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 1,202,677 | 37,583.66 | 9,545,354 | 343,541 | 339,262 | 10,735.66 | 10,601.94 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 1,200,513 | 37,516.03 | 9,541,026 | 341,377 | 337,098 | 10,668.03 | 10,534.31 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 2,022,519 | 20,225.19 | 10,667,038 | 1,188,324 | 1,102,991 | 11,883.24 | 11,029.91 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 3,123,055 | 31,230.55 | 12,874,110 | 2,300,199 | 2,216,334 | 23,001.99 | 22,163.34 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 1,886,116 | 18,861.16 | 10,402,232 | 1,055,276 | 969,823 | 10,552.76 | 9,698.23 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,065,125 | 30,651.25 | 12,770,250 | 2,242,155 | 2,158,290 | 22,421.55 | 21,582.90 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,655,555 | 51,736.09 | 10,447,110 | 816,793 | 732,918 | 25,524.78 | 22,903.69 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 1,824,411 | 57,012.84 | 10,784,822 | 985,649 | 901,774 | 30,801.53 | 28,180.44 |
| set | stable | 100 | find-first | 1 / keys | 1 | 951,333 | 951,333 | 8,520,666 | 116,206 | 111,795 | 116,206 | 111,795 |
| set | stable | 100 | find-last | 100 / keys | 1 | 1,006,062 | 10,060.62 | 8,630,124 | 170,935 | 166,524 | 1,709.35 | 1,665.24 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 1,005,689 | 10,056.89 | 8,629,378 | 171,023 | 166,612 | 1,710.23 | 1,666.12 |
| set | stable | 100 | first | 1 / call | 1 | 951,734 | 951,734 | 8,523,468 | 116,588 | 112,177 | 116,588 | 112,177 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 1,004,289 | 10,042.89 | 8,626,578 | 170,132 | 165,721 | 1,701.32 | 1,657.21 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 1,005,056 | 10,050.56 | 8,636,112 | 170,823 | 166,412 | 1,708.23 | 1,664.12 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 3,086,583 | 30,865.83 | 12,801,166 | 2,251,452 | 2,166,119 | 22,514.52 | 21,661.19 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 1,202,231 | 37,569.72 | 9,534,462 | 343,190 | 338,911 | 10,724.69 | 10,590.97 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 1,183,870 | 36,995.94 | 9,497,740 | 340,322 | 336,043 | 10,635.06 | 10,501.34 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,678,471 | 52,452.22 | 10,492,942 | 819,383 | 735,660 | 25,605.72 | 22,989.38 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 1,847,033 | 57,719.78 | 10,830,066 | 987,945 | 904,222 | 30,873.28 | 28,256.94 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 1,186,773 | 1,186,773 | 9,011,546 | 350,018 | 266,143 | 350,018 | 266,143 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 1,885,504 | 18,855.04 | 10,405,008 | 1,054,626 | 969,173 | 10,546.26 | 9,691.73 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,053,032 | 30,530.32 | 12,750,064 | 2,229,133 | 2,145,268 | 22,291.33 | 21,452.68 |
| set | stable | 100 | is-empty | 1 / call | 1 | 848,717 | 848,717 | 8,323,434 | 13,514 | 9,002 | 13,514 | 9,002 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 963,048 | 38,521.92 | 8,554,096 | 127,917 | 123,506 | 5,116.68 | 4,940.24 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 1,006,166 | 10,061.66 | 8,630,332 | 172,009 | 167,598 | 1,720.09 | 1,675.98 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 964,963 | 30,155.09 | 8,547,926 | 130,806 | 126,395 | 4,087.69 | 3,949.84 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 973,663 | 30,426.97 | 8,583,326 | 138,456 | 134,045 | 4,326.75 | 4,188.91 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 1,012,792 | 10,127.92 | 8,651,584 | 178,559 | 174,148 | 1,785.59 | 1,741.48 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 967,372 | 30,230.38 | 8,560,744 | 133,139 | 128,728 | 4,160.59 | 4,022.75 |
| set | stable | 100 | last | 1 / call | 1 | 875,236 | 875,236 | 8,368,472 | 40,109 | 35,698 | 40,109 | 35,698 |
| set | stable | 100 | len | 1 / call | 1 | 848,631 | 848,631 | 8,313,262 | 13,523 | 9,011 | 13,523 | 9,011 |
| set | stable | 100 | new-empty | 1 / call | 1 | 1,237,152 | 1,237,152 | 9,090,304 | 403,014 | 317,839 | 403,014 | 317,839 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 3,521,200 | 110,037.50 | 13,670,400 | 2,664,740 | 2,581,017 | 83,273.12 | 80,656.78 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 3,501,934 | 109,435.44 | 13,629,868 | 2,646,646 | 2,562,923 | 82,707.69 | 80,091.34 |
| set | stable | 100 | populate | 100 / entry | 1 | 3,023,189 | 30,231.89 | 14,278,378 | 2,174,935 | 2,088,604 | 21,749.35 | 20,886.04 |
| set | stable | 100 | range-empty | 1 / call | 1 | 870,305 | 870,305 | 8,360,610 | 36,129 | 31,718 | 36,129 | 31,718 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 979,057 | 30,595.53 | 8,594,114 | 143,291 | 138,880 | 4,477.84 | 4,340 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 986,716 | 30,834.88 | 8,617,432 | 149,358 | 144,947 | 4,667.44 | 4,529.59 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 979,903 | 30,621.97 | 8,603,806 | 142,545 | 138,134 | 4,454.53 | 4,316.69 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 985,850 | 30,807.81 | 8,623,700 | 148,416 | 144,005 | 4,638 | 4,500.16 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 845,583 | 845,583 | 8,319,166 | 10,452 | 5,940 | 10,452 | 5,940 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,764,943 | 55,154.47 | 10,665,886 | 905,855 | 822,132 | 28,307.97 | 25,691.62 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 3,541,484 | 110,671.38 | 14,218,968 | 2,682,396 | 2,598,673 | 83,824.88 | 81,208.53 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,693,502 | 46,935.02 | 16,009,004 | 3,857,878 | 3,774,003 | 38,578.78 | 37,740.03 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,748,888 | 54,652.75 | 10,629,776 | 905,331 | 821,608 | 28,291.59 | 25,675.25 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 3,550,050 | 110,939.06 | 14,232,100 | 2,691,000 | 2,607,277 | 84,093.75 | 81,477.41 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,655,856 | 51,745.50 | 10,455,712 | 816,622 | 732,747 | 25,519.44 | 22,898.34 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 1,824,712 | 57,022.25 | 10,793,424 | 985,478 | 901,603 | 30,796.19 | 28,175.09 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 1,082,318 | 10,823.18 | 8,790,636 | 248,085 | 243,674 | 2,480.85 | 2,436.74 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 964,236 | 30,132.38 | 8,554,472 | 130,003 | 125,592 | 4,062.59 | 3,924.75 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 967,156 | 30,223.62 | 8,568,312 | 131,968 | 127,557 | 4,124 | 3,986.16 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 2,627,926 | 26,279.26 | 11,875,852 | 1,797,181 | 1,711,728 | 17,971.81 | 17,117.28 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 6,307,717 | 31,538.58 | 25,883,434 | 4,659,971 | 4,492,241 | 23,299.85 | 22,461.21 |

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
- Runner: `135abed74d476884c77eeafdb5ef7d8c683b6a9d4daf7d5f319ff0d418d9dfaa`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `24612fb915cd13cb3f61af51caf4d3b820cb316d39bee8ba50949333bcfd64d7` (the stored gzip bytes); generator SHA-256: `dbeca839d4d68f23daf9ecf8408c826bdd4d919436be2eed336ced1bae0d8a9e`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Target | Bytes | SHA-256 |
|---|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | wasm64 | 1,049,409 | `82e9106d03e384d72b8984841a4ace0383f88e9ad5378bc51621128794d70a19` |
| [append-log-stable](artifacts/append-log-stable.wasm) | wasm64 | 1,049,454 | `6e19196cdc859d0c7bb25055485a0bc19959bc2a5a996aba8321d6c580887bc3` |
| [blob-retained](artifacts/blob-retained.wasm) | wasm64 | 1,001,337 | `2cdfdafd1e357b8ea40caf60cebb3a26034712a1495fbcfac1c8bef44506b2d3` |
| [blob-stable](artifacts/blob-stable.wasm) | wasm64 | 1,001,710 | `1f9332680dc1a3754b3d628e42bfa0d132cb816c18c4d1b953a1e7dc11ceab97` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | wasm64 | 1,044,370 | `5da2bca356c30a9784f871c8053f82aec6ac86cd411e3983e668d60cd2259507` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | wasm64 | 1,044,423 | `3eeb3ad009a109157513355b150a7a9615e74dd06cb6ac3fba4177d73fe89449` |
| [cell-retained](artifacts/cell-retained.wasm) | wasm64 | 1,000,918 | `056cffa064fa0498a84f4fdcf5dbc19c51edd2c01178e71f543cb0302af8caa7` |
| [cell-stable](artifacts/cell-stable.wasm) | wasm64 | 1,000,963 | `bfd4c0bd88ffddd3160b00f85197a886b1f4595c3b51768816acffe3b7e6812a` |
| [deque-retained](artifacts/deque-retained.wasm) | wasm64 | 1,049,008 | `cbcacb51b09bc0376e82e51078098703e9700aa94e114bc6fa20f9a5bc0f5f1c` |
| [deque-stable](artifacts/deque-stable.wasm) | wasm64 | 1,049,053 | `90de0ae0cbc681c1da71803c232fb05436ff14180b8a56daef3e526c8e808be8` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | wasm64 | 1,124,443 | `7218242776a314965319c0c866622b02a7f30322e99e4a1ac99d3b41bc9924d1` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | wasm64 | 1,124,496 | `55f133c06e880b493ced18ff7a3d9fc365688a9a117bcc5747f75bd059fd70f1` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | wasm64 | 1,102,565 | `ae96b87378a991f634b1be37fc0437ca096d471621d6da106e677a8150b088c0` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | wasm64 | 1,102,618 | `50069b52c304ea2065a5295bb8f56c4c31ebabf0b717b43781798fac9f4a2818` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | wasm64 | 1,045,828 | `e818b70876141e84f144ca59b64ded9919ce8c9dd5d3eb1b9d71b2a4feb78f39` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | wasm64 | 1,045,873 | `62cbba327c07d4eea18fe8ccc3c39a27fa1361041b6fc134dee107405d7dff50` |
| [map-retained](artifacts/map-retained.wasm) | wasm64 | 1,293,622 | `9efc2f598ff91b5d2962e5847a4d68179cbe8cc4a7c11b2d95b7a23de976ecb8` |
| [map-stable](artifacts/map-stable.wasm) | wasm64 | 1,292,596 | `05d41d2d4b5c5493f13ce8cdff1c25e2833e46bef380d14f11568802a3fc9450` |
| [node-store-retained](artifacts/node-store-retained.wasm) | wasm64 | 1,114,269 | `d161699f441361880376fee377befc5b76c86d35809644e54858d646f7179732` |
| [node-store-stable](artifacts/node-store-stable.wasm) | wasm64 | 1,114,324 | `8dd88ffb8f60f3df0f0e82909a41eb5395be0d659109d1548d690000cc09cad0` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | wasm64 | 1,108,882 | `96a7f7b6db1b99398bf8e27786146d91d4b07e015a1e49900569e9169a0bfec8` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | wasm64 | 1,108,935 | `80d38bb483e2ac164cd159825025acb1e71d25caed4a84bb8bfaad2ffd4706d2` |
| [rtree-retained](artifacts/rtree-retained.wasm) | wasm64 | 1,028,345 | `33a2ba6da8d3b620ee8755aa76345e72b8610a1cdf64cc4ff1ae486358d22be0` |
| [rtree-stable](artifacts/rtree-stable.wasm) | wasm64 | 1,028,369 | `b735cd512855f885d954c5c8e060ed7ecea2758571f503dec798ff71e575cdd6` |
| [set-retained](artifacts/set-retained.wasm) | wasm64 | 1,215,393 | `13952d2a0d6a46348f979d6c57c655a47c8e67c295257179a576c538f35fcd3b` |
| [set-stable](artifacts/set-stable.wasm) | wasm64 | 1,215,465 | `ad82c5bf9ed61eccaf502ccc6533d9a728657dee216ced9a7b845af7af23188c` |
