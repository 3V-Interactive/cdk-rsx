# cdk-rsx collection API benchmark — 2026-10-18 15:13:41 UTC

Focused configuration (complete for the selected cases): 184 cases, 184 verified samples, 1,350 measured canister messages; 1 trial(s) per case. Sizes: 100,000. Placements: retained, stable.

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
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 1,008,258 | 1,008,258 | 8,632,516 | 189,250 | 185,033 | 189,250 | 185,033 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 96,153,361 | 961.53 | 198,922,722 | 95,334,353 | 95,330,136 | 953.34 | 953.30 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 1,008,287 | 1,008,287 | 8,632,574 | 189,279 | 185,062 | 189,279 | 185,062 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 97,053,382 | 970.53 | 200,722,764 | 96,234,374 | 96,230,157 | 962.34 | 962.30 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,903,045,837 | 29,030.46 | 6,454,851,674 | 2,822,747,490 | 2,814,367,227 | 28,227.47 | 28,143.67 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 2,780,141 | 86,879.41 | 12,180,282 | 1,961,095 | 1,875,593 | 61,284.22 | 58,612.28 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 1,532,842 | 47,901.31 | 9,689,684 | 714,298 | 710,081 | 22,321.81 | 22,190.03 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 1,076,934 | 1,076,934 | 8,803,868 | 258,076 | 253,973 | 258,076 | 253,973 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 1,076,810 | 1,076,810 | 8,803,620 | 257,952 | 253,849 | 257,952 | 253,849 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 1,204,305,045 | 12,043.05 | 2,415,232,090 | 1,203,487,711 | 1,203,400,758 | 12,034.88 | 12,034.01 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,248,937,566 | 32,489.38 | 7,148,971,132 | 3,166,761,829 | 3,158,381,586 | 31,667.62 | 31,583.82 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 1,273,781 | 39,805.66 | 9,179,562 | 454,774 | 450,557 | 14,211.69 | 14,079.91 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 1,527,016 | 47,719.25 | 9,690,032 | 707,971 | 703,754 | 22,124.09 | 21,992.31 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 1,402,736 | 1,402,736 | 9,439,472 | 583,211 | 497,709 | 583,211 | 497,709 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 1,159,214 | 1,159,214 | 8,952,428 | 340,150 | 254,648 | 340,150 | 254,648 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,026,714 | 282,084.81 | 25,189,428 | 8,203,316 | 8,117,803 | 256,353.62 | 253,681.34 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,337,449 | 73,045.28 | 11,810,898 | 1,514,051 | 1,428,538 | 47,314.09 | 44,641.81 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,953,779 | 92,305.59 | 13,043,558 | 2,130,381 | 2,044,868 | 66,574.41 | 63,902.12 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,330,287,968 | 13,302.88 | 2,667,205,936 | 1,329,471,439 | 1,329,384,473 | 13,294.71 | 13,293.84 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,949,011,821 | 19,490.12 | 4,550,295,642 | 1,866,824,912 | 1,858,444,669 | 18,668.25 | 18,584.45 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 1,008,902 | 1,008,902 | 8,635,804 | 189,269 | 185,052 | 189,269 | 185,052 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,953,843 | 969.54 | 200,525,686 | 96,134,210 | 96,129,993 | 961.34 | 961.30 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 53,344,066 | 1,066.86 | 113,306,132 | 52,524,433 | 52,520,216 | 1,050.47 | 1,050.38 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,953,068 | 969.53 | 200,524,136 | 96,134,357 | 96,130,140 | 961.34 | 961.30 |
| map | retained | 100,000 | first | 1 / calls | 1 | 1,009,402 | 1,009,402 | 8,638,804 | 189,750 | 185,533 | 189,750 | 185,533 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 105,152,779 | 1,051.53 | 216,923,558 | 104,334,292 | 104,330,075 | 1,043.34 | 1,043.30 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,852,315 | 978.52 | 202,330,630 | 97,033,752 | 97,029,535 | 970.34 | 970.30 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 2,532,159,021 | 25,321.59 | 5,070,946,042 | 2,531,341,891 | 2,531,254,925 | 25,313.42 | 25,312.55 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 5,265,683 | 164,552.59 | 17,661,366 | 4,425,141 | 4,420,924 | 138,285.66 | 138,153.88 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 1,158,160 | 1,158,160 | 8,948,320 | 338,654 | 334,437 | 338,654 | 334,437 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 1,157,873 | 1,157,873 | 8,967,746 | 338,390 | 334,287 | 338,390 | 334,287 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 1,076,436 | 1,076,436 | 8,804,872 | 257,875 | 253,772 | 257,875 | 253,772 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 1,077,176 | 1,077,176 | 8,786,352 | 258,131 | 253,914 | 258,131 | 253,914 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 1,490,550 | 1,490,550 | 9,619,100 | 670,987 | 585,485 | 670,987 | 585,485 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 1,491,713 | 1,491,713 | 9,621,426 | 672,150 | 586,648 | 672,150 | 586,648 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 831,630 | 831,630 | 8,289,260 | 12,527 | 8,429 | 12,527 | 8,429 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 1,527,163 | 47,723.84 | 9,682,326 | 708,194 | 703,977 | 22,131.06 | 21,999.28 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 99,052,797 | 990.53 | 204,723,594 | 98,234,310 | 98,230,093 | 982.34 | 982.30 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 1,188,650 | 37,145.31 | 8,995,300 | 370,163 | 365,946 | 11,567.59 | 11,435.81 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 1,402,199 | 43,818.72 | 9,440,398 | 583,154 | 578,937 | 18,223.56 | 18,091.78 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 102,726,472 | 1,027.26 | 212,078,944 | 101,907,909 | 101,903,692 | 1,019.08 | 1,019.04 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 1,325,215 | 41,412.97 | 9,276,430 | 506,652 | 502,435 | 15,832.88 | 15,701.09 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 68,258,719 | 682.59 | 143,135,438 | 67,440,232 | 67,436,015 | 674.40 | 674.36 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 1,097,112 | 34,284.75 | 8,812,224 | 278,625 | 274,408 | 8,707.03 | 8,575.25 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 1,316,567 | 41,142.72 | 9,287,134 | 497,925 | 493,708 | 15,560.16 | 15,428.38 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 1,274,695 | 39,834.22 | 9,195,390 | 456,129 | 451,912 | 14,254.03 | 14,122.25 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,845,544 | 708.46 | 148,317,088 | 70,026,981 | 70,022,764 | 700.27 | 700.23 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 1,231,802 | 38,493.81 | 9,089,604 | 413,239 | 409,022 | 12,913.72 | 12,781.94 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 1,275,165 | 39,848.91 | 9,186,330 | 456,120 | 451,903 | 14,253.75 | 14,121.97 |
| map | retained | 100,000 | last | 1 / calls | 1 | 1,101,924 | 1,101,924 | 8,821,848 | 282,291 | 278,074 | 282,291 | 278,074 |
| map | retained | 100,000 | len | 1 / calls | 1 | 831,533 | 831,533 | 8,279,066 | 12,525 | 8,427 | 12,525 | 8,427 |
| map | retained | 100,000 | new | 1 / calls | 1 | 1,066,095 | 1,066,095 | 8,764,190 | 248,927 | 162,359 | 248,927 | 162,359 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 1,110,588 | 1,110,588 | 8,849,176 | 291,045 | 205,543 | 291,045 | 205,543 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 1,355,928 | 1,355,928 | 9,337,856 | 536,219 | 450,717 | 536,219 | 450,717 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 4,316,484,340 | 43,164.84 | 11,502,264,680 | 4,180,773,180 | 4,163,788,552 | 41,807.73 | 41,637.89 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 1,489,839 | 1,489,839 | 9,611,678 | 670,297 | 584,795 | 670,297 | 584,795 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 1,491,002 | 1,491,002 | 9,614,004 | 671,460 | 585,958 | 671,460 | 585,958 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 1,574,844 | 49,213.88 | 9,793,688 | 756,297 | 752,080 | 23,634.28 | 23,502.50 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 1,532,997 | 47,906.16 | 9,701,994 | 713,417 | 709,200 | 22,294.28 | 22,162.50 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 1,316,687 | 41,146.47 | 9,285,374 | 498,064 | 493,847 | 15,564.50 | 15,432.72 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 1,274,295 | 39,821.72 | 9,192,590 | 455,748 | 451,531 | 14,242.12 | 14,110.34 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 1,573,480 | 49,171.25 | 9,798,960 | 754,857 | 750,640 | 23,589.28 | 23,457.50 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 1,530,622 | 47,831.94 | 9,705,244 | 712,075 | 707,858 | 22,252.34 | 22,120.56 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 1,364,534 | 1,364,534 | 9,367,068 | 544,971 | 459,469 | 544,971 | 459,469 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 1,174,526 | 1,174,526 | 8,987,052 | 354,963 | 269,461 | 354,963 | 269,461 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 1,483,390 | 1,483,390 | 9,606,780 | 663,808 | 578,306 | 663,808 | 578,306 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 1,159,202 | 1,159,202 | 8,958,404 | 340,081 | 254,579 | 340,081 | 254,579 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,077,192,212 | 60,771.92 | 12,804,892,424 | 5,996,128,622 | 5,987,748,359 | 59,961.29 | 59,877.48 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,867,861 | 89,620.66 | 12,357,722 | 2,049,444 | 1,963,942 | 64,045.12 | 61,373.19 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 1,226,956 | 38,342.38 | 9,101,912 | 409,817 | 405,600 | 12,806.78 | 12,675 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 1,399,945 | 43,748.28 | 9,451,890 | 582,768 | 578,551 | 18,211.50 | 18,079.72 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 1,226,508 | 38,328.38 | 9,105,016 | 409,331 | 405,114 | 12,791.59 | 12,659.81 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 1,226,479 | 38,327.47 | 9,102,958 | 409,321 | 405,104 | 12,791.28 | 12,659.50 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 1,401,134 | 43,785.44 | 9,444,268 | 582,032 | 577,815 | 18,188.50 | 18,056.72 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 1,398,952 | 43,717.25 | 9,453,904 | 581,737 | 577,520 | 18,179.28 | 18,047.50 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 830,416 | 830,416 | 8,284,832 | 11,872 | 7,774 | 11,872 | 7,774 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 1,490,949 | 1,490,949 | 9,615,898 | 671,424 | 585,922 | 671,424 | 585,922 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 1,491,266 | 1,491,266 | 9,616,532 | 672,202 | 586,700 | 672,202 | 586,700 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 1,446,024 | 1,446,024 | 9,538,048 | 625,624 | 540,122 | 625,624 | 540,122 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 1,174,418 | 1,174,418 | 8,994,836 | 354,940 | 269,438 | 354,940 | 269,438 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 1,444,908 | 1,444,908 | 9,523,816 | 625,383 | 539,881 | 625,383 | 539,881 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 1,174,027 | 1,174,027 | 8,982,054 | 354,963 | 269,461 | 354,963 | 269,461 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,945,460 | 92,045.62 | 13,034,920 | 2,122,232 | 2,036,719 | 66,319.75 | 63,647.47 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,853,221 | 1,968.53 | 400,332,442 | 196,034,658 | 196,030,441 | 1,960.35 | 1,960.30 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 1,220,370 | 38,136.56 | 9,066,740 | 401,807 | 397,590 | 12,556.47 | 12,424.69 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 1,273,292 | 39,790.38 | 9,180,584 | 454,266 | 450,049 | 14,195.81 | 14,064.03 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 1,526,219 | 47,694.34 | 9,678,438 | 707,656 | 703,439 | 22,114.25 | 21,982.47 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 1,483,407 | 1,483,407 | 9,604,814 | 663,844 | 578,342 | 663,844 | 578,342 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 1,496,731 | 1,496,731 | 9,631,462 | 677,168 | 591,666 | 677,168 | 591,666 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 98,552,401 | 985.52 | 203,726,802 | 97,733,876 | 97,729,659 | 977.34 | 977.30 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 1,188,094 | 37,127.94 | 8,998,188 | 369,569 | 365,352 | 11,549.03 | 11,417.25 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 1,526,564 | 47,705.12 | 9,693,128 | 707,481 | 703,264 | 22,108.78 | 21,977 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 942,225 | 942,225 | 8,500,450 | 122,165 | 117,749 | 122,165 | 117,749 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 99,257,683 | 992.58 | 205,131,366 | 98,437,623 | 98,433,207 | 984.38 | 984.33 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 942,254 | 942,254 | 8,500,508 | 122,194 | 117,778 | 122,194 | 117,778 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 100,157,704 | 1,001.58 | 206,931,408 | 99,337,644 | 99,333,228 | 993.38 | 993.33 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 3,012,800,248 | 30,128.00 | 6,674,360,496 | 2,932,456,916 | 2,924,046,200 | 29,324.57 | 29,240.46 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,978,471 | 93,077.22 | 12,576,942 | 2,158,373 | 2,072,682 | 67,449.16 | 64,771.31 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 907,078 | 28,346.19 | 8,438,156 | 88,134 | 83,604 | 2,754.19 | 2,612.62 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 854,185 | 854,185 | 8,358,370 | 31,064 | 26,652 | 31,064 | 26,652 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 854,061 | 854,061 | 8,358,122 | 30,940 | 26,528 | 30,940 | 26,528 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 1,161,785,036 | 11,617.85 | 2,330,192,072 | 1,160,967,146 | 1,160,879,894 | 11,609.67 | 11,608.80 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,517,467,020 | 35,174.67 | 7,686,030,040 | 3,436,480,443 | 3,428,069,626 | 34,364.80 | 34,280.70 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 887,974 | 27,749.19 | 8,407,948 | 69,179 | 64,649 | 2,161.84 | 2,020.28 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 900,949 | 28,154.66 | 8,437,898 | 82,116 | 77,586 | 2,566.12 | 2,424.56 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 1,177,148 | 1,177,148 | 8,988,296 | 355,940 | 270,249 | 355,940 | 270,249 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 933,655 | 933,655 | 8,501,310 | 112,908 | 27,217 | 112,908 | 27,217 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,626,756 | 269,586.12 | 24,389,512 | 7,802,309 | 7,716,494 | 243,822.16 | 241,140.44 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,577,893 | 80,559.16 | 12,291,786 | 1,753,446 | 1,667,631 | 54,795.19 | 52,113.47 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,352,066 | 104,752.06 | 13,840,132 | 2,527,619 | 2,441,804 | 78,988.09 | 76,306.38 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,680,745,977 | 16,807.46 | 3,368,121,954 | 1,679,928,236 | 1,679,840,984 | 16,799.28 | 16,798.41 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,857,736,508 | 18,577.37 | 4,367,745,016 | 1,776,738,759 | 1,768,327,942 | 17,767.39 | 17,683.28 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 942,869 | 942,869 | 8,503,738 | 122,184 | 117,768 | 122,184 | 117,768 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 100,058,165 | 1,000.58 | 206,734,330 | 99,237,480 | 99,233,064 | 992.37 | 992.33 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,904,858 | 1,098.08 | 116,427,716 | 54,084,173 | 54,079,757 | 1,081.66 | 1,081.57 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 100,057,390 | 1,000.57 | 206,732,780 | 99,237,627 | 99,233,211 | 992.38 | 992.33 |
| map | stable | 100,000 | first | 1 / calls | 1 | 943,369 | 943,369 | 8,506,738 | 122,665 | 118,249 | 122,665 | 118,249 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 108,256,563 | 1,082.57 | 223,131,126 | 107,437,676 | 107,433,146 | 1,074.38 | 1,074.33 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,956,099 | 1,009.56 | 208,538,198 | 100,137,136 | 100,132,606 | 1,001.37 | 1,001.33 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 3,207,267,872 | 32,072.68 | 6,421,163,744 | 3,206,450,150 | 3,206,362,898 | 32,064.50 | 32,063.63 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 2,162,211 | 67,569.09 | 11,454,422 | 1,318,629 | 1,314,078 | 41,207.16 | 41,064.94 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 852,565 | 852,565 | 8,337,130 | 31,376 | 26,960 | 31,376 | 26,960 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 855,222 | 855,222 | 8,362,444 | 31,476 | 27,064 | 31,476 | 27,064 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 853,687 | 853,687 | 8,359,374 | 30,863 | 26,451 | 30,863 | 26,451 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 851,483 | 851,483 | 8,334,966 | 30,755 | 26,339 | 30,755 | 26,339 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 1,344,776 | 1,344,776 | 9,327,552 | 523,530 | 437,839 | 523,530 | 437,839 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 1,346,164 | 1,346,164 | 9,330,328 | 524,918 | 439,227 | 524,918 | 439,227 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 832,643 | 832,643 | 8,291,286 | 12,810 | 8,647 | 12,810 | 8,647 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 901,096 | 28,159.25 | 8,430,192 | 82,339 | 77,809 | 2,573.09 | 2,431.53 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 102,156,581 | 1,021.57 | 210,931,162 | 101,337,694 | 101,333,164 | 1,013.38 | 1,013.33 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 962,769 | 30,086.53 | 8,543,538 | 143,882 | 139,352 | 4,496.31 | 4,354.75 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 933,277 | 29,164.91 | 8,502,554 | 114,444 | 109,914 | 3,576.38 | 3,434.81 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,958,705 | 1,059.59 | 218,543,410 | 105,139,742 | 105,135,212 | 1,051.40 | 1,051.35 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 937,439 | 29,294.97 | 8,500,878 | 118,476 | 113,946 | 3,702.38 | 3,560.81 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,756,601 | 717.57 | 150,131,202 | 70,937,714 | 70,933,184 | 709.38 | 709.33 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 951,364 | 29,730.12 | 8,520,728 | 132,477 | 127,947 | 4,139.91 | 3,998.34 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 933,091 | 29,159.09 | 8,520,182 | 110,182 | 105,656 | 3,443.19 | 3,301.75 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 892,897 | 27,903.03 | 8,431,794 | 70,064 | 65,538 | 2,189.50 | 2,048.06 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 74,512,211 | 745.12 | 155,650,422 | 73,693,248 | 73,688,718 | 736.93 | 736.89 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 924,206 | 28,881.44 | 8,474,412 | 105,243 | 100,713 | 3,288.84 | 3,147.28 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 889,358 | 27,792.44 | 8,414,716 | 70,525 | 65,995 | 2,203.91 | 2,062.34 |
| map | stable | 100,000 | last | 1 / calls | 1 | 875,809 | 875,809 | 8,369,618 | 55,124 | 50,708 | 55,124 | 50,708 |
| map | stable | 100,000 | len | 1 / calls | 1 | 832,546 | 832,546 | 8,281,092 | 12,808 | 8,645 | 12,808 | 8,645 |
| map | stable | 100,000 | new | 1 / calls | 1 | 1,218,897 | 1,218,897 | 9,069,794 | 401,137 | 314,287 | 401,137 | 314,287 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 1,203,896 | 1,203,896 | 9,035,792 | 383,341 | 297,650 | 383,341 | 297,650 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 1,209,825 | 1,209,825 | 9,045,650 | 389,064 | 303,373 | 389,064 | 303,373 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 5,073,299,895 | 50,733.00 | 13,015,895,790 | 4,937,684,436 | 4,920,663,351 | 49,376.84 | 49,206.63 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 1,343,062 | 1,343,062 | 9,318,124 | 523,065 | 437,260 | 523,065 | 437,260 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 1,344,450 | 1,344,450 | 9,320,900 | 524,453 | 438,648 | 524,453 | 438,648 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 1,194,504 | 37,328.25 | 9,033,008 | 371,690 | 367,164 | 11,615.31 | 11,473.88 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 1,150,993 | 35,968.53 | 8,937,986 | 330,958 | 326,428 | 10,342.44 | 10,200.88 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 934,063 | 29,189.47 | 8,520,126 | 111,173 | 106,647 | 3,474.16 | 3,332.72 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 892,726 | 27,897.69 | 8,429,452 | 69,912 | 65,386 | 2,184.75 | 2,043.31 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 1,194,034 | 37,313.56 | 9,040,068 | 371,144 | 366,618 | 11,598.25 | 11,456.81 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 1,152,413 | 36,012.91 | 8,948,826 | 329,599 | 325,073 | 10,299.97 | 10,158.53 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 1,218,628 | 1,218,628 | 9,075,256 | 397,382 | 311,691 | 397,382 | 311,691 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 948,967 | 948,967 | 8,535,934 | 127,721 | 42,030 | 127,721 | 42,030 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 1,337,709 | 1,337,709 | 9,315,418 | 516,444 | 430,753 | 516,444 | 430,753 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 933,643 | 933,643 | 8,507,286 | 112,839 | 27,148 | 112,839 | 27,148 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,615,046,036 | 66,150.46 | 13,880,600,072 | 6,534,067,838 | 6,525,657,008 | 65,340.68 | 65,256.57 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 3,170,730 | 99,085.31 | 12,963,460 | 2,349,840 | 2,264,035 | 73,432.50 | 70,751.09 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 923,318 | 28,853.69 | 8,494,636 | 101,920 | 97,394 | 3,185 | 3,043.56 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 936,168 | 29,255.25 | 8,524,336 | 114,732 | 110,206 | 3,585.38 | 3,443.94 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 922,870 | 28,839.69 | 8,497,740 | 101,434 | 96,908 | 3,169.81 | 3,028.38 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 922,841 | 28,838.78 | 8,495,682 | 101,424 | 96,898 | 3,169.50 | 3,028.06 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 932,212 | 29,131.62 | 8,506,424 | 113,322 | 108,792 | 3,541.31 | 3,399.75 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 935,175 | 29,224.22 | 8,526,350 | 113,701 | 109,175 | 3,553.16 | 3,411.72 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 830,988 | 830,988 | 8,285,976 | 12,044 | 7,881 | 12,044 | 7,881 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 1,345,273 | 1,345,273 | 9,324,546 | 524,065 | 438,374 | 524,065 | 438,374 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 1,345,717 | 1,345,717 | 9,325,434 | 524,970 | 439,279 | 524,970 | 439,279 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 1,221,844 | 1,221,844 | 9,089,688 | 398,155 | 312,464 | 398,155 | 312,464 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 950,963 | 950,963 | 8,547,926 | 128,196 | 42,505 | 128,196 | 42,505 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 1,219,100 | 1,219,100 | 9,072,200 | 397,892 | 312,201 | 397,892 | 312,201 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 948,468 | 948,468 | 8,530,936 | 127,721 | 42,030 | 127,721 | 42,030 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,355,891 | 104,871.59 | 13,855,782 | 2,528,827 | 2,443,012 | 79,025.84 | 76,344.12 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,957,005 | 1,999.57 | 406,540,010 | 199,138,042 | 199,133,512 | 1,991.38 | 1,991.34 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 994,489 | 31,077.78 | 8,614,978 | 175,526 | 170,996 | 5,485.19 | 5,343.62 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 887,485 | 27,733.91 | 8,408,970 | 68,671 | 64,141 | 2,145.97 | 2,004.41 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 900,760 | 28,148.75 | 8,427,520 | 81,797 | 77,267 | 2,556.16 | 2,414.59 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 1,337,726 | 1,337,726 | 9,313,452 | 516,480 | 430,789 | 516,480 | 430,789 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 1,518,859 | 1,518,859 | 9,675,718 | 697,613 | 611,922 | 697,613 | 611,922 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 101,656,185 | 1,016.56 | 209,934,370 | 100,837,260 | 100,832,730 | 1,008.37 | 1,008.33 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 962,213 | 30,069.16 | 8,546,426 | 143,288 | 138,758 | 4,477.75 | 4,336.19 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 900,497 | 28,140.53 | 8,440,994 | 81,626 | 77,096 | 2,550.81 | 2,409.25 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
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
- Archived raw-file SHA-256: `261f54a07d4098b8f7648eeb355b0b57fac66b421e87ed2440af07424a4dfa67` (the stored gzip bytes); generator SHA-256: `3b25f592d40df1d03fddcdd03e59bdf4d511607efd66050b10b8914eb00bec93`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [map-retained](artifacts/map-retained.wasm) | 1,290,659 | `02a8adfc57bc95aecff1a6333323149fa96a8751bbc252b852ce9debfdb46154` |
| [map-stable](artifacts/map-stable.wasm) | 1,289,621 | `b8e5d534999a73b394216d8d107c17794216f8f8c57079c60fefec0960ba5bcf` |
