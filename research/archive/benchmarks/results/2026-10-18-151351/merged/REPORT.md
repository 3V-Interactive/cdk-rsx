# cdk-rsx collection API benchmark — 2026-10-18 15:14:45 UTC

Focused configuration (complete for the selected cases): 184 cases, 184 verified samples, 184 measured canister messages; 1 trial(s) per case. Sizes: 100. Placements: retained, stable.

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
| map | retained | 100 | all_false_first | 1 / entries | 1 | 901,134 | 901,134 | 7,517,134 | 111,560 | 106,995 | 111,560 | 106,995 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 966,112 | 9,661.12 | 7,582,112 | 176,538 | 171,973 | 1,765.38 | 1,719.73 |
| map | retained | 100 | any_first | 1 / entries | 1 | 901,119 | 901,119 | 7,517,119 | 111,545 | 106,980 | 111,545 | 106,980 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 966,097 | 9,660.97 | 7,582,097 | 176,523 | 171,958 | 1,765.23 | 1,719.58 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,980,348 | 19,803.48 | 8,600,348 | 1,190,500 | 1,105,843 | 11,905 | 11,058.43 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 1,396,431 | 43,638.47 | 8,016,431 | 606,821 | 522,164 | 18,963.16 | 16,317.62 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 922,067 | 36,882.68 | 7,546,067 | 133,355 | 128,790 | 5,334.20 | 5,151.60 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 890,246 | 890,246 | 7,540,246 | 98,807 | 94,242 | 98,807 | 94,242 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 890,169 | 890,169 | 7,540,169 | 98,730 | 94,165 | 98,730 | 94,165 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,243,473 | 22,434.73 | 8,865,473 | 1,455,480 | 1,369,557 | 14,554.80 | 13,695.57 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,083,835 | 30,838.35 | 9,711,835 | 2,304,658 | 2,220,001 | 23,046.58 | 22,200.01 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 908,403 | 36,336.12 | 7,540,403 | 119,933 | 115,368 | 4,797.32 | 4,614.72 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 916,960 | 36,678.40 | 7,552,960 | 128,454 | 123,889 | 5,138.16 | 4,955.56 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 971,325 | 971,325 | 7,605,325 | 181,499 | 96,842 | 181,499 | 96,842 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 887,913 | 887,913 | 7,521,913 | 98,538 | 13,881 | 98,538 | 13,881 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,334,251 | 41,695.34 | 8,470,251 | 540,354 | 455,697 | 16,886.06 | 14,240.53 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,364,452 | 42,639.12 | 8,500,452 | 570,555 | 485,898 | 17,829.84 | 15,184.31 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,578,892 | 49,340.38 | 8,714,892 | 784,995 | 700,338 | 24,531.09 | 21,885.56 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,217,420 | 22,174.20 | 8,847,420 | 1,429,679 | 1,343,756 | 14,296.79 | 13,437.56 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,149,741 | 21,497.41 | 8,789,741 | 1,370,560 | 1,285,903 | 13,705.60 | 12,859.03 |
| map | retained | 100 | find_first | 1 / entries | 1 | 901,696 | 901,696 | 7,519,696 | 111,518 | 106,953 | 111,518 | 106,953 |
| map | retained | 100 | find_last | 100 / entries | 1 | 966,353 | 9,663.53 | 7,584,353 | 176,175 | 171,610 | 1,761.75 | 1,716.10 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 931,867 | 18,271.90 | 7,549,867 | 141,689 | 137,124 | 2,778.22 | 2,688.71 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 965,578 | 9,655.78 | 7,583,578 | 176,302 | 171,737 | 1,763.02 | 1,717.37 |
| map | retained | 100 | first | 1 / calls | 1 | 902,229 | 902,229 | 7,522,229 | 112,033 | 107,468 | 112,033 | 107,468 |
| map | retained | 100 | fold | 100 / entries | 1 | 968,441 | 9,684.41 | 7,586,441 | 179,783 | 175,218 | 1,797.83 | 1,752.18 |
| map | retained | 100 | for_each | 100 / entries | 1 | 965,359 | 9,653.59 | 7,591,359 | 176,629 | 172,064 | 1,766.29 | 1,720.64 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 2,994,651 | 29,946.51 | 9,622,651 | 2,204,997 | 2,119,091 | 22,049.97 | 21,190.91 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 1,020,516 | 31,891.12 | 8,150,516 | 210,529 | 206,089 | 6,579.03 | 6,440.28 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 888,906 | 888,906 | 7,520,906 | 99,098 | 94,533 | 99,098 | 94,533 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 891,160 | 891,160 | 7,543,160 | 99,117 | 94,552 | 99,117 | 94,552 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 889,854 | 889,854 | 7,541,854 | 98,713 | 94,148 | 98,713 | 94,148 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 888,049 | 888,049 | 7,520,049 | 98,692 | 94,127 | 98,692 | 94,127 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 976,641 | 976,641 | 7,614,641 | 186,779 | 102,122 | 186,779 | 102,122 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 978,215 | 978,215 | 7,616,215 | 188,353 | 103,696 | 188,353 | 103,696 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 801,904 | 801,904 | 7,427,904 | 12,197 | 7,959 | 12,197 | 7,959 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 917,138 | 36,685.52 | 7,545,138 | 128,600 | 124,035 | 5,144 | 4,961.40 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 966,924 | 9,669.24 | 7,584,924 | 178,266 | 173,701 | 1,782.66 | 1,737.01 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 917,589 | 28,674.66 | 7,535,589 | 128,931 | 124,366 | 4,029.09 | 3,886.44 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 921,615 | 28,800.47 | 7,557,615 | 133,109 | 128,544 | 4,159.66 | 4,017 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 974,136 | 9,741.36 | 7,600,136 | 185,406 | 180,841 | 1,854.06 | 1,808.41 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 925,311 | 28,915.97 | 7,551,311 | 136,581 | 132,016 | 4,268.16 | 4,125.50 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 937,949 | 9,379.49 | 7,555,949 | 149,291 | 144,726 | 1,492.91 | 1,447.26 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 907,031 | 28,344.72 | 7,525,031 | 118,373 | 113,808 | 3,699.16 | 3,556.50 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 916,349 | 36,653.96 | 7,570,349 | 125,555 | 120,990 | 5,022.20 | 4,839.60 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 911,632 | 36,465.28 | 7,557,632 | 120,907 | 116,342 | 4,836.28 | 4,653.68 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 944,345 | 9,443.45 | 7,570,345 | 155,615 | 151,050 | 1,556.15 | 1,510.50 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 913,674 | 28,552.31 | 7,539,674 | 124,944 | 120,379 | 3,904.50 | 3,761.84 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 909,646 | 36,385.84 | 7,545,646 | 121,140 | 116,575 | 4,845.60 | 4,663 |
| map | retained | 100 | last | 1 / calls | 1 | 904,356 | 904,356 | 7,522,356 | 114,178 | 109,613 | 114,178 | 109,613 |
| map | retained | 100 | len | 1 / calls | 1 | 801,819 | 801,819 | 7,417,819 | 12,202 | 7,964 | 12,202 | 7,964 |
| map | retained | 100 | new | 1 / calls | 1 | 1,031,462 | 1,031,462 | 7,663,462 | 241,876 | 156,301 | 241,876 | 156,301 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 1,003,329 | 1,003,329 | 7,631,329 | 213,076 | 128,419 | 213,076 | 128,419 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 996,900 | 996,900 | 7,622,900 | 206,650 | 121,993 | 206,650 | 121,993 |
| map | retained | 100 | populate | 100 / entry | 1 | 2,882,368 | 28,823.68 | 10,956,368 | 2,243,746 | 2,159,024 | 22,437.46 | 21,590.24 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 974,995 | 974,995 | 7,606,995 | 186,316 | 101,659 | 186,316 | 101,659 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 976,567 | 976,567 | 7,608,567 | 187,888 | 103,231 | 187,888 | 103,231 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 928,027 | 37,121.08 | 7,572,027 | 137,219 | 132,654 | 5,488.76 | 5,306.16 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 921,004 | 36,840.16 | 7,557,004 | 132,289 | 127,724 | 5,291.56 | 5,108.96 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 915,848 | 36,633.92 | 7,567,848 | 125,072 | 120,507 | 5,002.88 | 4,820.28 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 911,660 | 36,466.40 | 7,555,660 | 120,852 | 116,287 | 4,834.08 | 4,651.48 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 927,018 | 37,080.72 | 7,579,018 | 136,242 | 131,677 | 5,449.68 | 5,267.08 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 922,563 | 36,902.52 | 7,566,563 | 131,755 | 127,190 | 5,270.20 | 5,087.60 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 1,071,756 | 1,071,756 | 7,709,756 | 281,894 | 197,237 | 281,894 | 197,237 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 901,442 | 901,442 | 7,539,442 | 111,580 | 26,923 | 111,580 | 26,923 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 972,131 | 972,131 | 7,612,131 | 182,251 | 97,594 | 182,251 | 97,594 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 887,935 | 887,935 | 7,527,935 | 98,506 | 13,849 | 98,506 | 13,849 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,628,369 | 46,283.69 | 11,250,369 | 3,837,478 | 3,752,821 | 38,374.78 | 37,528.21 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 1,683,669 | 52,614.66 | 8,305,669 | 892,778 | 808,121 | 27,899.31 | 25,253.78 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 913,910 | 28,559.69 | 7,561,910 | 123,382 | 118,817 | 3,855.69 | 3,713.03 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 923,576 | 28,861.75 | 7,575,576 | 133,012 | 128,447 | 4,156.62 | 4,013.97 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 913,517 | 28,547.41 | 7,565,517 | 122,953 | 118,388 | 3,842.28 | 3,699.62 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 913,494 | 28,546.69 | 7,563,494 | 122,948 | 118,383 | 3,842.12 | 3,699.47 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 921,183 | 28,786.97 | 7,563,183 | 132,623 | 128,058 | 4,144.47 | 4,001.81 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 923,026 | 28,844.56 | 7,579,026 | 132,426 | 127,861 | 4,138.31 | 3,995.66 |
| map | retained | 100 | storage | 1 / calls | 1 | 801,093 | 801,093 | 7,425,093 | 11,527 | 7,289 | 11,527 | 7,289 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 976,924 | 976,924 | 7,610,924 | 187,098 | 102,441 | 187,098 | 102,441 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 977,709 | 977,709 | 7,611,709 | 188,334 | 103,677 | 188,334 | 103,677 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 1,073,779 | 1,073,779 | 7,719,779 | 281,787 | 197,130 | 281,787 | 197,130 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 902,723 | 902,723 | 7,548,723 | 111,633 | 26,976 | 111,633 | 26,976 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 1,072,024 | 1,072,024 | 7,706,024 | 282,198 | 197,541 | 282,198 | 197,541 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 900,921 | 900,921 | 7,534,921 | 111,546 | 26,889 | 111,546 | 26,889 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,578,475 | 49,327.34 | 8,722,475 | 785,642 | 700,985 | 24,551.31 | 21,905.78 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 994,465 | 9,944.65 | 7,620,465 | 205,735 | 201,170 | 2,057.35 | 2,011.70 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 926,362 | 28,948.81 | 7,552,362 | 137,632 | 133,067 | 4,301 | 4,158.34 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 909,604 | 36,384.16 | 7,543,604 | 121,116 | 116,551 | 4,844.64 | 4,662.04 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 916,897 | 36,675.88 | 7,542,897 | 128,167 | 123,602 | 5,126.68 | 4,944.08 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 972,144 | 972,144 | 7,610,144 | 182,282 | 97,625 | 182,282 | 97,625 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 981,415 | 981,415 | 7,619,415 | 191,553 | 106,896 | 191,553 | 106,896 |
| map | retained | 100 | values_full | 100 / entries | 1 | 965,568 | 9,655.68 | 7,587,568 | 176,874 | 172,309 | 1,768.74 | 1,723.09 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 916,913 | 28,653.53 | 7,538,913 | 128,219 | 123,654 | 4,006.84 | 3,864.19 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 916,459 | 36,658.36 | 7,556,459 | 127,917 | 123,352 | 5,116.68 | 4,934.08 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 910,947 | 910,947 | 7,526,947 | 117,242 | 112,731 | 117,242 | 112,731 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 978,517 | 9,785.17 | 7,594,517 | 184,812 | 180,301 | 1,848.12 | 1,803.01 |
| map | stable | 100 | any_first | 1 / entries | 1 | 910,932 | 910,932 | 7,526,932 | 117,227 | 112,716 | 117,227 | 112,716 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 978,502 | 9,785.02 | 7,594,502 | 184,797 | 180,286 | 1,847.97 | 1,802.86 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,152,774 | 21,527.74 | 8,772,774 | 1,359,033 | 1,274,088 | 13,590.33 | 12,740.88 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 1,580,240 | 49,382.50 | 8,200,240 | 786,499 | 701,554 | 24,578.09 | 21,923.56 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 933,208 | 37,328.32 | 7,557,208 | 138,621 | 134,110 | 5,544.84 | 5,364.40 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 819,248 | 819,248 | 7,469,248 | 25,378 | 20,789 | 25,378 | 20,789 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 819,171 | 819,171 | 7,469,171 | 25,301 | 20,712 | 25,301 | 20,712 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,203,231 | 22,032.31 | 8,825,231 | 1,411,559 | 1,325,361 | 14,115.59 | 13,253.61 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 3,361,196 | 33,611.96 | 9,989,196 | 2,574,898 | 2,489,953 | 25,748.98 | 24,899.53 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 921,028 | 36,841.12 | 7,553,028 | 126,690 | 122,179 | 5,067.60 | 4,887.16 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 929,392 | 37,175.68 | 7,565,392 | 135,018 | 130,507 | 5,400.72 | 5,220.28 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 1,142,639 | 1,142,639 | 7,776,639 | 348,499 | 263,554 | 348,499 | 263,554 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 899,245 | 899,245 | 7,533,245 | 105,556 | 20,611 | 105,556 | 20,611 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,620,521 | 50,641.28 | 8,756,521 | 824,895 | 739,950 | 25,777.97 | 23,123.44 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,652,825 | 51,650.78 | 8,788,825 | 857,199 | 772,254 | 26,787.47 | 24,132.94 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,864,123 | 58,253.84 | 9,000,123 | 1,068,497 | 983,552 | 33,390.53 | 30,736 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,285,364 | 22,853.64 | 8,915,364 | 1,493,938 | 1,407,740 | 14,939.38 | 14,077.40 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,225,554 | 22,255.54 | 8,865,554 | 1,439,252 | 1,354,307 | 14,392.52 | 13,543.07 |
| map | stable | 100 | find_first | 1 / entries | 1 | 911,509 | 911,509 | 7,529,509 | 117,200 | 112,689 | 117,200 | 112,689 |
| map | stable | 100 | find_last | 100 / entries | 1 | 978,758 | 9,787.58 | 7,596,758 | 184,449 | 179,938 | 1,844.49 | 1,799.38 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 943,070 | 18,491.57 | 7,561,070 | 148,761 | 144,250 | 2,916.88 | 2,828.43 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 977,983 | 9,779.83 | 7,595,983 | 184,576 | 180,065 | 1,845.76 | 1,800.65 |
| map | stable | 100 | first | 1 / calls | 1 | 912,042 | 912,042 | 7,532,042 | 117,715 | 113,204 | 117,715 | 113,204 |
| map | stable | 100 | fold | 100 / entries | 1 | 982,590 | 9,825.90 | 7,600,590 | 188,057 | 183,546 | 1,880.57 | 1,835.46 |
| map | stable | 100 | for_each | 100 / entries | 1 | 979,508 | 9,795.08 | 7,605,508 | 184,903 | 180,392 | 1,849.03 | 1,803.92 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 3,240,628 | 32,406.28 | 9,868,628 | 2,448,524 | 2,362,340 | 24,485.24 | 23,623.40 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 1,166,169 | 36,442.78 | 8,296,169 | 351,668 | 346,932 | 10,989.62 | 10,841.62 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 899,701 | 899,701 | 7,531,701 | 105,579 | 101,068 | 105,579 | 101,068 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 900,258 | 900,258 | 7,552,258 | 105,784 | 101,195 | 105,784 | 101,195 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 818,856 | 818,856 | 7,470,856 | 25,284 | 20,695 | 25,284 | 20,695 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 818,748 | 818,748 | 7,450,748 | 25,077 | 20,566 | 25,077 | 20,566 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 1,147,585 | 1,147,585 | 7,785,585 | 353,409 | 268,464 | 353,409 | 268,464 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 1,149,551 | 1,149,551 | 7,787,551 | 355,375 | 270,430 | 355,375 | 270,430 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 806,743 | 806,743 | 7,432,743 | 12,857 | 8,340 | 12,857 | 8,340 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 929,570 | 37,182.80 | 7,557,570 | 135,164 | 130,653 | 5,406.56 | 5,226.12 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 981,073 | 9,810.73 | 7,599,073 | 186,540 | 182,029 | 1,865.40 | 1,820.29 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 929,841 | 29,057.53 | 7,547,841 | 135,308 | 130,797 | 4,228.38 | 4,087.41 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 934,073 | 29,189.78 | 7,570,073 | 139,699 | 135,088 | 4,365.59 | 4,221.50 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 987,812 | 9,878.12 | 7,613,812 | 193,207 | 188,596 | 1,932.07 | 1,885.96 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 936,902 | 29,278.19 | 7,562,902 | 142,297 | 137,686 | 4,446.78 | 4,302.69 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 952,922 | 9,529.22 | 7,570,922 | 158,389 | 153,878 | 1,583.89 | 1,538.78 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 919,676 | 28,739.88 | 7,537,676 | 125,143 | 120,632 | 3,910.72 | 3,769.75 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 925,683 | 37,027.32 | 7,579,683 | 131,941 | 127,226 | 5,277.64 | 5,089.04 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 921,446 | 36,857.84 | 7,567,446 | 127,773 | 123,158 | 5,110.92 | 4,926.32 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 958,442 | 9,584.42 | 7,584,442 | 163,837 | 159,226 | 1,638.37 | 1,592.26 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 925,443 | 28,920.09 | 7,551,443 | 130,838 | 126,227 | 4,088.69 | 3,944.59 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 922,271 | 36,890.84 | 7,558,271 | 127,897 | 123,386 | 5,115.88 | 4,935.44 |
| map | stable | 100 | last | 1 / calls | 1 | 834,981 | 834,981 | 7,452,981 | 40,672 | 36,161 | 40,672 | 36,161 |
| map | stable | 100 | len | 1 / calls | 1 | 806,658 | 806,658 | 7,422,658 | 12,862 | 8,345 | 12,862 | 8,345 |
| map | stable | 100 | new | 1 / calls | 1 | 1,186,507 | 1,186,507 | 7,818,507 | 394,471 | 308,648 | 394,471 | 308,648 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 1,174,240 | 1,174,240 | 7,802,240 | 380,058 | 295,113 | 380,058 | 295,113 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 1,168,021 | 1,168,021 | 7,794,021 | 373,640 | 288,695 | 373,640 | 288,695 |
| map | stable | 100 | populate | 100 / entry | 1 | 3,102,519 | 31,025.19 | 11,176,519 | 2,464,363 | 2,379,319 | 24,643.63 | 23,793.19 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 1,147,873 | 1,147,873 | 7,779,873 | 352,946 | 268,001 | 352,946 | 268,001 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 1,149,837 | 1,149,837 | 7,781,837 | 354,910 | 269,965 | 354,910 | 269,965 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 939,761 | 37,590.44 | 7,583,761 | 146,005 | 141,290 | 5,840.20 | 5,651.60 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 936,608 | 37,464.32 | 7,572,608 | 141,645 | 137,134 | 5,665.80 | 5,485.36 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 926,027 | 37,041.08 | 7,578,027 | 132,303 | 127,588 | 5,292.12 | 5,103.52 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 921,243 | 36,849.72 | 7,565,243 | 127,487 | 122,872 | 5,099.48 | 4,914.88 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 939,597 | 37,583.88 | 7,591,597 | 145,873 | 141,158 | 5,834.92 | 5,646.32 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 934,574 | 37,382.96 | 7,578,574 | 140,818 | 136,203 | 5,632.72 | 5,448.12 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 1,244,888 | 1,244,888 | 7,882,888 | 450,712 | 365,767 | 450,712 | 365,767 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 912,774 | 912,774 | 7,550,774 | 118,598 | 33,653 | 118,598 | 33,653 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 1,143,164 | 1,143,164 | 7,783,164 | 348,970 | 264,025 | 348,970 | 264,025 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 899,267 | 899,267 | 7,539,267 | 105,524 | 20,579 | 105,524 | 20,579 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,055,490 | 50,554.90 | 11,677,490 | 4,261,831 | 4,176,886 | 42,618.31 | 41,768.86 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,910,586 | 59,705.81 | 8,532,586 | 1,116,927 | 1,031,982 | 34,903.97 | 32,249.44 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 923,930 | 28,872.81 | 7,571,930 | 130,427 | 125,712 | 4,075.84 | 3,928.50 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 933,638 | 29,176.19 | 7,585,638 | 140,099 | 135,384 | 4,378.09 | 4,230.75 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 923,537 | 28,860.53 | 7,575,537 | 129,998 | 125,283 | 4,062.44 | 3,915.09 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 923,514 | 28,859.81 | 7,573,514 | 129,993 | 125,278 | 4,062.28 | 3,914.94 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 933,641 | 29,176.28 | 7,575,641 | 139,213 | 134,602 | 4,350.41 | 4,206.31 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 933,088 | 29,159 | 7,589,088 | 139,513 | 134,798 | 4,359.78 | 4,212.44 |
| map | stable | 100 | storage | 1 / calls | 1 | 806,865 | 806,865 | 7,430,865 | 12,278 | 7,670 | 12,278 | 7,670 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 1,147,964 | 1,147,964 | 7,781,964 | 353,824 | 268,879 | 353,824 | 268,879 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 1,149,045 | 1,149,045 | 7,783,045 | 355,356 | 270,411 | 355,356 | 270,411 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 1,246,585 | 1,246,585 | 7,892,585 | 452,162 | 367,217 | 452,162 | 367,217 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 912,177 | 912,177 | 7,558,177 | 118,656 | 33,711 | 118,656 | 33,711 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 1,245,252 | 1,245,252 | 7,879,252 | 451,112 | 366,167 | 451,112 | 366,167 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 912,253 | 912,253 | 7,546,253 | 118,564 | 33,619 | 118,564 | 33,619 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,865,405 | 58,293.91 | 9,009,405 | 1,069,793 | 984,848 | 33,431.03 | 30,776.50 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 1,008,614 | 10,086.14 | 7,634,614 | 214,009 | 209,498 | 2,140.09 | 2,094.98 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 938,614 | 29,331.69 | 7,564,614 | 144,009 | 139,498 | 4,500.28 | 4,359.31 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 922,229 | 36,889.16 | 7,556,229 | 127,873 | 123,362 | 5,114.92 | 4,934.48 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 929,344 | 37,173.76 | 7,555,344 | 134,739 | 130,228 | 5,389.56 | 5,209.12 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 1,143,177 | 1,143,177 | 7,781,177 | 349,001 | 264,056 | 349,001 | 264,056 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 1,156,945 | 1,156,945 | 7,794,945 | 362,769 | 277,824 | 362,769 | 277,824 |
| map | stable | 100 | values_full | 100 / entries | 1 | 979,717 | 9,797.17 | 7,601,717 | 185,148 | 180,637 | 1,851.48 | 1,806.37 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 929,165 | 29,036.41 | 7,551,165 | 134,596 | 130,085 | 4,206.12 | 4,065.16 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 928,891 | 37,155.64 | 7,568,891 | 134,481 | 129,970 | 5,379.24 | 5,198.80 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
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

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `Iterator::collect` | map/collect_seek75_page32 |
| `Iterator::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32, map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32, map/keys_full, map/keys_prefix32, map/keys_rev_full, map/keys_rev_prefix32, map/values_full, map/values_prefix32 |
| `Iterator::try_fold` | map/try_fold_full, map/try_fold_prefix32 |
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
| `MapKeys::next` | map/keys_full, map/keys_prefix32 |
| `MapKeys::try_next` | map/keys_try_next_seek75_page32 |
| `MapReverseCursor::keys` | map/reverse_cursor_keys_seek75_page32 |
| `MapReverseCursor::next` | map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32 |
| `MapReverseCursor::try_next` | map/reverse_try_next_seek75_page32 |
| `MapReverseCursor::try_next_key` | map/reverse_try_next_key_seek75_page32 |
| `MapReverseCursor::values` | map/reverse_cursor_values_seek75_page32, map/reverse_values_try_next_seek75_page32 |
| `MapReverseKeys::next` | map/keys_rev_full, map/keys_rev_prefix32 |
| `MapReverseKeys::try_next` | map/reverse_keys_try_next_seek75_page32 |
| `MapValues::next` | map/values_full, map/values_prefix32 |
| `MapValues::try_next` | map/reverse_values_try_next_seek75_page32, map/values_try_next_seek75_page32 |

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
- Archived raw-file SHA-256: `b1a2118352d31f462e4a6975589b6a7c56adfa39b26934dda63bc2ef86691e7b` (the stored gzip bytes); generator SHA-256: `3b25f592d40df1d03fddcdd03e59bdf4d511607efd66050b10b8914eb00bec93`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [map-retained](artifacts/map-retained.wasm) | 1,229,438 | `a7ae2b10f010ffcf17768f10f346bd7c22d899c6581ce9a18dc2c4270965699e` |
| [map-stable](artifacts/map-stable.wasm) | 1,228,370 | `0d6b2e0be7dc01eaf9ad48fdd01a087588122e971177416276633b6aa1b63d35` |
