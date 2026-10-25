# cdk-rsx collection API benchmark — 2026-10-17 15:27:57 UTC

Focused configuration (complete for the selected cases): 1,092 cases, 3,276 verified samples, 12,618 measured canister messages; 3 trial(s) per case. Sizes: 100, 100,000. Placements: retained, stable.

Raw verified outputs and per-message snapshots: [api.json.gz](api.json.gz). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

## Measurement boundaries

performance_counter(0). Body includes root scope admission/finalization; inner includes module field access, collection operation, output allocation/checksum. Candid decoding/encoding, request construction, snapshot control, preparation, verification and memory queries excluded. Read workloads execute as updates with immutable scoped access.

Each row reports the median of measured totals, and divides that median by the declared number of units. Operations that stream or clear in several bounded messages sum those measured messages. Setup and verification are outside the timed samples. `populate` measures construction of the initial population; it does not imply separate timing of every constructor. The raw run records its setup and output checks. Cell and Blob sizes denote bytes; Bloom filter sizes denote configured capacity; other collection sizes denote entries unless the case unit says otherwise. Bloom filters have no exact cardinality: `state.entries` is null, never a capacity or insertion count disguised as cardinality.

Wasm/stable figures are committed IC capacities. Store counters are separately named and may overlap; do not add allocated, reserved and pooled bytes. Net means after minus before, including negative changes. The maximum observed committed snapshot samples message boundaries; it is **not an intra-call memory peak**. Allocation traffic, temporary peak heap, dirty pages and billed cycles are **unavailable** unless explicitly recorded by the runner. No absent metric is zero-filled. One trial supplies no repeatability evidence; repeated deterministic trials do not cover other payload types or key distributions.

This is the current RSX API suite. It does not establish a comparison with mo:fast or upstream stable structures; such comparisons require matched workloads and recorded reference runs.

All canonical workloads use module-owned persistent memory and ordinary scoped field access. Fixture composition changed from historical direct collection bindings; body deltas are not isolated algorithm changes.

**New collection trace:** hash-map/hash-set/radix-map/bloom-filter use shuffled integer ordinals 0..size; map values equal keys, radix keys are BE8; differs from BTreeMap full-width alternating-key trace

**Radix auxiliary corpus:** corpus32_* uses a fixed separate 32-key long-prefix/branching/binary-key corpus; size remains the main numeric population, not the auxiliary corpus size

**Hash partition probe:** insert_partition_boundary_probe inserts key100123 at every size; historical baseline16 leaf-partition probe, not a selected32 split-boundary guarantee

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,130 | 98,329 | 1,841.30 | 983.29 |
| cell | retained | 100 | get | 100 / byte | 1 | 97,298 | 12,820 | 972.98 | 128.20 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,409 | 100,900 | 186,409 | 100,900 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 201,472 | 115,681 | 201,472 | 115,681 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 184,457 | 98,666 | 184,457 | 98,666 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 181,525 | 96,087 | 181,525 | 96,087 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 197,767 | 111,976 | 197,767 | 111,976 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 180,627 | 94,849 | 180,627 | 94,849 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,257 | 95,456 | 181,257 | 95,456 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,306,942 | 2,221,141 | 23.07 | 22.21 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,415,932 | 1,331,454 | 14.16 | 13.31 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,222,685 | 1,137,176 | 1,222,685 | 1,137,176 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,603,640 | 2,517,574 | 2,603,640 | 2,517,574 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,602,716 | 2,516,650 | 2,602,716 | 2,516,650 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 341,525 | 256,087 | 341,525 | 256,087 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,280,942 | 1,194,876 | 1,280,942 | 1,194,876 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,018 | 1,193,952 | 1,280,018 | 1,193,952 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 970,750 | 884,684 | 970,750 | 884,684 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,134 | 259,997 | 3,461.34 | 2,599.97 |
| cell | stable | 100 | get | 100 / byte | 1 | 179,199 | 94,385 | 1,791.99 | 943.85 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,165 | 262,320 | 348,165 | 262,320 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 364,503 | 278,376 | 364,503 | 278,376 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,115 | 260,988 | 347,115 | 260,988 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 344,414 | 258,640 | 344,414 | 258,640 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 359,133 | 273,006 | 359,133 | 273,006 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,388 | 255,274 | 341,388 | 255,274 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,239 | 256,115 | 342,239 | 256,115 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,829,233 | 2,743,082 | 28.29 | 27.43 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 1,938,148 | 1,853,320 | 19.38 | 18.53 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,375 | 1,294,530 | 1,380,375 | 1,294,530 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 2,965,419 | 2,879,163 | 2,965,419 | 2,879,163 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 2,964,495 | 2,878,239 | 2,964,495 | 2,878,239 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,114 | 416,340 | 502,114 | 416,340 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,281,703 | 1,195,415 | 1,281,703 | 1,195,415 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,280,779 | 1,194,491 | 1,280,779 | 1,194,491 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 971,511 | 885,223 | 971,511 | 885,223 |
| deque | retained | 100 | back | 1 / entry | 1 | 94,662 | 10,310 | 94,662 | 10,310 |
| deque | retained | 100 | front | 1 / entry | 1 | 94,636 | 10,284 | 94,636 | 10,284 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 169,111 | 84,759 | 5,284.72 | 2,648.72 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 95,282 | 10,930 | 95,282 | 10,930 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 93,570 | 9,218 | 93,570 | 9,218 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 93,236 | 8,884 | 93,236 | 8,884 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 108,288 | 23,936 | 2,123.29 | 469.33 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 118,164 | 33,812 | 1,181.64 | 338.12 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 108,281 | 23,929 | 2,123.16 | 469.20 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 118,157 | 33,805 | 1,181.57 | 338.05 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 108,310 | 23,958 | 2,123.73 | 469.76 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 118,186 | 33,834 | 1,181.86 | 338.34 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 94,257 | 9,905 | 94,257 | 9,905 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 103,195 | 18,843 | 3,224.84 | 588.84 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 116,627 | 32,275 | 1,166.27 | 322.75 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 102,841 | 18,489 | 3,213.78 | 577.78 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 100,161 | 15,809 | 3,130.03 | 494.03 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 95,120 | 10,768 | 95,120 | 10,768 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 94,835 | 10,483 | 94,835 | 10,483 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 116,153 | 31,801 | 1,161.53 | 318.01 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 102,534 | 18,182 | 3,204.19 | 568.19 |
| deque | retained | 100 | len | 1 / call | 1 | 93,243 | 8,891 | 93,243 | 8,891 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,146 | 228,687 | 9,817.06 | 7,146.47 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,288 | 92,829 | 178,288 | 92,829 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,240 | 237,781 | 10,101.25 | 7,430.66 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 178,709 | 93,250 | 178,709 | 93,250 |
| deque | retained | 100 | populate | 100 / entry | 1 | 639,758 | 554,554 | 6,397.58 | 5,545.54 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,066 | 231,607 | 9,908.31 | 7,237.72 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 177,968 | 92,509 | 177,968 | 92,509 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,452 | 245,993 | 10,357.88 | 7,687.28 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,429 | 92,970 | 178,429 | 92,970 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 94,755 | 10,403 | 94,755 | 10,403 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 100,502 | 16,150 | 3,140.69 | 504.69 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 97,267 | 12,915 | 12,158.38 | 1,614.38 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 216,263 | 130,804 | 2,162.63 | 1,308.04 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,255 | 102,796 | 5,882.97 | 3,212.38 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 174,778 | 90,439 | 174,778 | 90,439 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 94,752 | 10,413 | 94,752 | 10,413 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,395,151 | 1,310,913 | 43,598.47 | 40,966.03 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 256,002 | 171,663 | 256,002 | 171,663 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 93,566 | 9,227 | 93,566 | 9,227 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 93,352 | 9,013 | 93,352 | 9,013 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,352,967 | 11,268,628 | 227.05 | 225.37 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,687,490 | 22,603,151 | 226.87 | 226.03 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,352,960 | 11,268,621 | 227.05 | 225.37 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,687,483 | 22,603,144 | 226.87 | 226.03 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,353,000 | 11,268,637 | 227.06 | 225.37 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,687,523 | 22,603,160 | 226.88 | 226.03 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 94,253 | 9,914 | 94,253 | 9,914 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 263,487 | 179,148 | 8,233.97 | 5,598.38 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 21,886,749 | 21,802,410 | 218.87 | 218.02 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 102,837 | 18,498 | 3,213.66 | 578.06 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 260,430 | 176,192 | 8,138.44 | 5,506 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 255,840 | 171,501 | 255,840 | 171,501 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 255,555 | 171,216 | 255,555 | 171,216 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,687,479 | 20,603,140 | 206.87 | 206.03 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 262,826 | 178,487 | 8,213.31 | 5,577.72 |
| deque | retained | 100,000 | len | 1 / call | 1 | 93,359 | 9,020 | 93,359 | 9,020 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,411 | 550,952 | 19,887.84 | 17,217.25 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,408 | 172,949 | 258,408 | 172,949 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,833 | 321,374 | 12,713.53 | 10,042.94 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 178,709 | 93,250 | 178,709 | 93,250 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,853,664 | 525,129,878 | 5,418.54 | 5,251.30 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 637,872 | 552,413 | 19,933.50 | 17,262.91 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 337,968 | 252,509 | 337,968 | 252,509 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,258 | 486,799 | 17,883.06 | 15,212.47 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,429 | 92,970 | 178,429 | 92,970 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 94,751 | 10,412 | 94,751 | 10,412 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 260,771 | 176,533 | 8,149.09 | 5,516.66 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 177,263 | 92,924 | 22,157.88 | 11,615.50 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 354,608 | 269,149 | 1,385.19 | 1,051.36 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,637 | 186,178 | 8,488.66 | 5,818.06 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,265 | 92,806 | 178,265 | 92,806 |
| deque | stable | 100 | back | 1 / entry | 1 | 175,565 | 90,991 | 175,565 | 90,991 |
| deque | stable | 100 | front | 1 / entry | 1 | 175,539 | 90,965 | 175,539 | 90,965 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 248,758 | 164,045 | 7,773.69 | 5,126.41 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 175,986 | 91,412 | 175,986 | 91,412 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 94,347 | 9,773 | 94,347 | 9,773 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 94,124 | 9,550 | 94,124 | 9,550 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 188,541 | 103,967 | 3,696.88 | 2,038.57 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 198,241 | 113,667 | 1,982.41 | 1,136.67 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 188,534 | 103,960 | 3,696.75 | 2,038.43 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 198,234 | 113,660 | 1,982.34 | 1,136.60 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 188,555 | 103,972 | 3,697.16 | 2,038.67 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 198,255 | 113,672 | 1,982.55 | 1,136.72 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 175,171 | 90,483 | 175,171 | 90,483 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 183,761 | 99,073 | 5,742.53 | 3,096.03 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 196,929 | 112,241 | 1,969.29 | 1,122.41 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 183,495 | 98,807 | 5,734.22 | 3,087.72 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 182,865 | 98,177 | 5,714.53 | 3,068.03 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 175,721 | 91,147 | 175,721 | 91,147 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 175,661 | 90,973 | 175,661 | 90,973 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 196,230 | 111,656 | 1,962.30 | 1,116.56 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 183,100 | 98,412 | 5,721.88 | 3,075.38 |
| deque | stable | 100 | len | 1 / call | 1 | 94,131 | 9,557 | 94,131 | 9,557 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,760 | 388,965 | 14,836.25 | 12,155.16 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,358 | 173,677 | 259,358 | 173,677 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,718 | 394,923 | 15,022.44 | 12,341.34 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 339,575 | 253,894 | 339,575 | 253,894 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,016 | 689,476 | 7,750.16 | 6,894.76 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,361 | 385,566 | 14,730.03 | 12,048.94 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 338,731 | 253,050 | 338,731 | 253,050 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 482,864 | 397,069 | 15,089.50 | 12,408.41 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,099 | 253,418 | 339,099 | 253,418 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 175,669 | 90,981 | 175,669 | 90,981 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 183,206 | 98,518 | 5,725.19 | 3,078.69 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 178,111 | 93,436 | 22,263.88 | 11,679.50 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,542 | 287,861 | 3,735.42 | 2,878.61 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,076 | 262,395 | 10,877.38 | 8,199.84 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,028 | 253,347 | 339,028 | 253,347 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 175,795 | 91,120 | 175,795 | 91,120 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 175,769 | 91,094 | 175,769 | 91,094 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 909,435 | 824,861 | 28,419.84 | 25,776.91 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 256,755 | 172,080 | 256,755 | 172,080 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 94,568 | 9,893 | 94,568 | 9,893 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 94,354 | 9,679 | 94,354 | 9,679 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 11,158,705 | 11,074,030 | 223.17 | 221.48 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 22,138,316 | 22,053,641 | 221.38 | 220.54 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 11,158,698 | 11,074,023 | 223.17 | 221.48 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 22,138,309 | 22,053,634 | 221.38 | 220.54 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 11,158,513 | 11,073,928 | 223.17 | 221.47 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 22,138,124 | 22,053,539 | 221.38 | 220.54 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 175,167 | 90,492 | 175,167 | 90,492 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 263,961 | 179,286 | 8,248.78 | 5,602.69 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 21,337,579 | 21,252,904 | 213.38 | 212.53 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 183,491 | 98,816 | 5,734.09 | 3,088 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,287 | 177,713 | 8,196.47 | 5,553.53 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 256,490 | 171,815 | 256,490 | 171,815 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 256,205 | 171,530 | 256,205 | 171,530 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 20,138,305 | 20,053,630 | 201.38 | 200.54 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 263,300 | 178,625 | 8,228.12 | 5,582.03 |
| deque | stable | 100,000 | len | 1 / call | 1 | 94,361 | 9,686 | 94,361 | 9,686 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 717,487 | 631,692 | 22,421.47 | 19,740.38 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,592 | 173,797 | 259,592 | 173,797 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,698 | 478,903 | 17,646.81 | 14,965.72 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 339,800 | 254,005 | 339,800 | 254,005 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 550,967,060 | 534,173,558 | 5,509.67 | 5,341.74 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 631,963 | 546,168 | 19,748.84 | 17,067.75 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 418,731 | 333,050 | 418,731 | 333,050 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,466 | 557,671 | 20,108.31 | 17,427.22 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,099 | 253,418 | 339,099 | 253,418 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 175,665 | 90,990 | 175,665 | 90,990 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,628 | 178,054 | 8,207.12 | 5,564.19 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,222 | 93,661 | 22,277.75 | 11,707.62 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 506,786 | 420,991 | 1,979.63 | 1,644.50 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,095 | 345,300 | 13,471.72 | 10,790.62 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,253 | 253,458 | 339,253 | 253,458 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 106,437 | 21,966 | 106,437 | 21,966 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 237,638 | 153,167 | 237,638 | 153,167 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 237,690 | 153,219 | 237,690 | 153,219 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 112,933 | 28,462 | 112,933 | 28,462 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 468,232 | 382,470 | 4,682.32 | 3,824.70 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 222,702 | 136,940 | 6,959.44 | 4,279.38 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 96,661 | 12,190 | 96,661 | 12,190 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 96,513 | 12,042 | 96,513 | 12,042 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 236,784 | 152,313 | 2,367.84 | 1,523.13 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 238,282 | 153,811 | 2,382.82 | 1,538.11 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 181,144 | 95,382 | 181,144 | 95,382 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 98,732 | 12,970 | 98,732 | 12,970 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 342,971 | 257,354 | 10,717.84 | 8,042.31 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 114,139 | 29,668 | 114,139 | 29,668 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 237,015 | 152,544 | 237,015 | 152,544 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 246,557 | 162,086 | 2,465.57 | 1,620.86 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 239,311 | 154,840 | 2,393.11 | 1,548.40 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 181,453 | 96,748 | 5,670.41 | 3,023.38 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 96,735 | 12,264 | 96,735 | 12,264 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 97,768 | 13,297 | 97,768 | 13,297 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 97,133 | 12,662 | 97,133 | 12,662 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 181,933 | 97,228 | 5,685.41 | 3,038.38 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 96,566 | 12,095 | 96,566 | 12,095 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 180,488 | 94,726 | 180,488 | 94,726 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 365,584 | 279,853 | 11,424.50 | 8,745.41 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 181,418 | 95,656 | 181,418 | 95,656 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 181,514 | 95,752 | 181,514 | 95,752 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 93,304 | 8,952 | 93,304 | 8,952 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 239,103 | 154,632 | 2,391.03 | 1,546.32 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 171,187 | 86,461 | 5,349.59 | 2,701.91 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 237,523 | 153,052 | 2,375.23 | 1,530.52 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 236,606 | 152,135 | 2,366.06 | 1,521.35 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 93,311 | 8,959 | 93,311 | 8,959 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 246,533 | 159,270 | 246,533 | 159,270 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 1,150,281 | 1,064,573 | 11,502.81 | 10,645.73 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 179,774 | 94,012 | 179,774 | 94,012 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 180,704 | 94,942 | 180,704 | 94,942 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 188,404 | 102,642 | 188,404 | 102,642 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,083 | 16,321 | 102,083 | 16,321 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 181,153 | 95,391 | 181,153 | 95,391 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 98,750 | 12,988 | 98,750 | 12,988 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 92,651 | 8,299 | 92,651 | 8,299 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 180,541 | 94,779 | 180,541 | 94,779 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 181,465 | 95,703 | 181,465 | 95,703 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 188,364 | 102,602 | 188,364 | 102,602 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,039 | 16,277 | 102,039 | 16,277 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 342,879 | 257,262 | 10,714.97 | 8,039.44 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 238,906 | 154,435 | 2,389.06 | 1,544.35 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 236,276 | 151,805 | 2,362.76 | 1,518.05 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 181,155 | 95,393 | 181,155 | 95,393 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 182,077 | 96,315 | 182,077 | 96,315 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 238,721 | 154,250 | 2,387.21 | 1,542.50 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 237,667 | 153,196 | 2,376.67 | 1,531.96 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 275,667 | 191,209 | 275,667 | 191,209 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 124,072,661 | 123,988,203 | 124,072,661 | 123,988,203 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 124,172,613 | 124,088,155 | 124,172,613 | 124,088,155 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 36,233,979 | 36,149,536 | 36,233,979 | 36,149,536 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 586,889,033 | 578,484,368 | 5,868.89 | 5,784.84 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 692,047 | 606,285 | 21,626.47 | 18,946.41 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 258,203 | 173,473 | 258,203 | 173,473 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,837 | 174,107 | 258,837 | 174,107 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 125,073,956 | 124,989,498 | 1,250.74 | 1,249.89 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 126,573,954 | 126,489,496 | 1,265.74 | 1,264.89 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 422,280 | 336,518 | 422,280 | 336,518 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 260,684 | 174,922 | 260,684 | 174,922 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,839,095 | 5,753,333 | 182,471.72 | 179,791.66 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 36,210,032 | 36,125,589 | 36,210,032 | 36,125,589 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 124,071,918 | 123,987,460 | 124,071,918 | 123,987,460 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 133,671,860 | 133,587,402 | 1,336.72 | 1,335.87 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 126,371,914 | 126,287,456 | 1,263.72 | 1,262.87 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 2,304,680 | 2,219,950 | 72,021.25 | 69,373.44 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 257,781 | 173,323 | 257,781 | 173,323 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 259,212 | 174,482 | 259,212 | 174,482 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 259,470 | 174,740 | 259,470 | 174,740 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 2,558,872 | 2,474,142 | 79,964.75 | 77,316.94 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,394 | 173,936 | 258,394 | 173,936 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 421,624 | 335,862 | 421,624 | 335,862 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 5,624,895 | 5,539,278 | 175,777.97 | 173,102.44 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 423,370 | 337,608 | 423,370 | 337,608 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 583,082 | 497,320 | 583,082 | 497,320 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,420 | 9,081 | 93,420 | 9,081 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 126,971,106 | 126,886,648 | 1,269.71 | 1,268.87 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 411,694 | 326,977 | 12,865.44 | 10,218.03 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 125,071,426 | 124,986,968 | 1,250.71 | 1,249.87 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 124,574,278 | 124,489,820 | 1,245.74 | 1,244.90 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 93,427 | 9,088 | 93,427 | 9,088 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 568,241 | 480,978 | 568,241 | 480,978 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 2,474,166,353 | 2,457,341,669 | 24,741.66 | 24,573.42 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 420,910 | 335,148 | 420,910 | 335,148 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 422,656 | 336,894 | 422,656 | 336,894 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 437,466 | 351,704 | 437,466 | 351,704 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 269,088 | 183,326 | 269,088 | 183,326 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 422,289 | 336,527 | 422,289 | 336,527 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 260,702 | 174,940 | 260,702 | 174,940 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 92,647 | 8,308 | 92,647 | 8,308 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 421,677 | 335,915 | 421,677 | 335,915 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 423,417 | 337,655 | 423,417 | 337,655 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 437,426 | 351,664 | 437,426 | 351,664 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 269,044 | 183,282 | 269,044 | 183,282 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,838,979 | 5,753,217 | 182,468.09 | 179,788.03 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 126,771,109 | 126,686,651 | 1,267.71 | 1,266.87 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 124,573,948 | 124,489,490 | 1,245.74 | 1,244.89 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 422,291 | 336,529 | 422,291 | 336,529 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 424,029 | 338,267 | 424,029 | 338,267 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 126,571,124 | 126,486,666 | 1,265.71 | 1,264.87 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 125,973,939 | 125,889,481 | 1,259.74 | 1,258.89 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 190,884 | 106,311 | 190,884 | 106,311 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 335,150 | 250,577 | 335,150 | 250,577 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 335,202 | 250,629 | 335,202 | 250,629 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 198,251 | 113,678 | 198,251 | 113,678 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 473,945 | 387,850 | 4,739.45 | 3,878.50 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 389,693 | 303,598 | 12,177.91 | 9,487.44 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 181,119 | 96,546 | 181,119 | 96,546 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 180,971 | 96,398 | 180,971 | 96,398 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 334,296 | 249,723 | 3,342.96 | 2,497.23 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 335,794 | 251,221 | 3,357.94 | 2,512.21 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 346,166 | 260,071 | 346,166 | 260,071 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 183,847 | 97,752 | 183,847 | 97,752 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 555,672 | 469,688 | 17,364.75 | 14,677.75 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 199,457 | 114,884 | 199,457 | 114,884 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 334,527 | 249,954 | 334,527 | 249,954 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 344,069 | 259,496 | 3,440.69 | 2,594.96 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 336,823 | 252,250 | 3,368.23 | 2,522.50 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 318,739 | 233,932 | 9,960.59 | 7,310.38 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 181,197 | 96,624 | 181,197 | 96,624 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 182,226 | 97,653 | 182,226 | 97,653 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 181,591 | 97,018 | 181,591 | 97,018 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 319,219 | 234,412 | 9,975.59 | 7,325.38 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 181,028 | 96,455 | 181,028 | 96,455 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 345,510 | 259,415 | 345,510 | 259,415 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 576,797 | 490,699 | 18,024.91 | 15,334.34 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 346,347 | 260,252 | 346,347 | 260,252 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 346,443 | 260,348 | 346,443 | 260,348 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 94,347 | 9,659 | 94,347 | 9,659 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 336,615 | 252,042 | 3,366.15 | 2,520.42 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 260,243 | 175,161 | 8,132.59 | 5,473.78 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 335,035 | 250,462 | 3,350.35 | 2,504.62 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 334,118 | 249,545 | 3,341.18 | 2,495.45 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 94,354 | 9,666 | 94,354 | 9,666 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 402,128 | 314,529 | 402,128 | 314,529 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 1,257,320 | 1,171,266 | 12,573.20 | 11,712.66 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 344,796 | 258,701 | 344,796 | 258,701 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 345,633 | 259,538 | 345,633 | 259,538 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 353,426 | 267,331 | 353,426 | 267,331 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 187,198 | 101,103 | 187,198 | 101,103 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 346,175 | 260,080 | 346,175 | 260,080 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 183,865 | 97,770 | 183,865 | 97,770 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 93,694 | 9,006 | 93,694 | 9,006 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 345,563 | 259,468 | 345,563 | 259,468 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 346,394 | 260,299 | 346,394 | 260,299 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 353,386 | 267,291 | 353,386 | 267,291 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 187,154 | 101,059 | 187,154 | 101,059 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 555,580 | 469,596 | 17,361.88 | 14,674.88 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 336,418 | 251,845 | 3,364.18 | 2,518.45 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 333,788 | 249,215 | 3,337.88 | 2,492.15 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 346,177 | 260,082 | 346,177 | 260,082 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 347,006 | 260,911 | 347,006 | 260,911 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 336,233 | 251,660 | 3,362.33 | 2,516.60 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 335,179 | 250,606 | 3,351.79 | 2,506.06 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 201,871 | 117,311 | 201,871 | 117,311 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 130,849,887 | 130,765,327 | 130,849,887 | 130,765,327 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 130,949,839 | 130,865,279 | 130,949,839 | 130,865,279 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 37,537,630 | 37,453,085 | 37,537,630 | 37,453,085 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 597,379,737 | 588,941,184 | 5,973.80 | 5,889.41 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 858,204 | 772,096 | 26,818.88 | 24,128 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 184,407 | 99,575 | 184,407 | 99,575 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,041 | 100,209 | 185,041 | 100,209 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 131,851,182 | 131,766,622 | 1,318.51 | 1,317.67 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 133,351,180 | 133,266,620 | 1,333.51 | 1,332.67 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 429,048 | 342,940 | 429,048 | 342,940 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 187,545 | 101,437 | 187,545 | 101,437 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,696,319 | 5,610,190 | 178,009.97 | 175,318.44 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 37,513,683 | 37,429,138 | 37,513,683 | 37,429,138 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 130,849,144 | 130,764,584 | 130,849,144 | 130,764,584 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 140,449,086 | 140,364,526 | 1,404.49 | 1,403.65 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 133,149,140 | 133,064,580 | 1,331.49 | 1,330.65 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 899,572 | 814,620 | 28,111.62 | 25,456.88 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 183,985 | 99,425 | 183,985 | 99,425 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 185,416 | 100,584 | 185,416 | 100,584 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 185,674 | 100,842 | 185,674 | 100,842 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 672,893 | 587,941 | 21,027.91 | 18,373.16 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 184,598 | 100,038 | 184,598 | 100,038 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 428,392 | 342,284 | 428,392 | 342,284 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 5,867,702 | 5,781,743 | 183,365.69 | 180,679.47 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 430,045 | 343,937 | 430,045 | 343,937 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 429,757 | 343,649 | 429,757 | 343,649 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,463 | 9,788 | 94,463 | 9,788 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 133,748,332 | 133,663,772 | 1,337.48 | 1,336.64 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 259,023 | 173,950 | 8,094.47 | 5,435.94 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 131,848,652 | 131,764,092 | 1,318.49 | 1,317.64 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 131,351,504 | 131,266,944 | 1,313.52 | 1,312.67 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 94,470 | 9,795 | 94,470 | 9,795 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 402,132 | 314,533 | 402,132 | 314,533 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 2,799,969,308 | 2,783,073,539 | 27,999.69 | 27,830.74 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 427,678 | 341,570 | 427,678 | 341,570 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 429,331 | 343,223 | 429,331 | 343,223 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 443,719 | 357,611 | 443,719 | 357,611 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 195,434 | 109,326 | 195,434 | 109,326 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 429,057 | 342,949 | 429,057 | 342,949 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 187,563 | 101,455 | 187,563 | 101,455 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 93,690 | 9,015 | 93,690 | 9,015 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 428,445 | 342,337 | 428,445 | 342,337 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 430,092 | 343,984 | 430,092 | 343,984 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 443,679 | 357,571 | 443,679 | 357,571 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 195,390 | 109,282 | 195,390 | 109,282 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 5,694,300 | 5,608,192 | 177,946.88 | 175,256 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 133,548,335 | 133,463,775 | 1,335.48 | 1,334.64 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 131,351,174 | 131,266,614 | 1,313.51 | 1,312.67 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 429,059 | 342,951 | 429,059 | 342,951 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 430,704 | 344,596 | 430,704 | 344,596 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 133,348,350 | 133,263,790 | 1,333.48 | 1,332.64 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 132,751,165 | 132,666,605 | 1,327.51 | 1,326.67 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 112,143 | 27,685 | 112,143 | 27,685 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 186,665 | 102,207 | 1,866.65 | 1,022.07 |
| map | retained | 100 | any_first | 1 / entries | 1 | 112,172 | 27,714 | 112,172 | 27,714 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 187,586 | 103,128 | 1,875.86 | 1,031.28 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,342,585 | 1,256,823 | 13,425.85 | 12,568.23 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 640,027 | 554,265 | 20,000.84 | 17,320.78 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 137,936 | 53,493 | 5,517.44 | 2,139.72 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 97,571 | 13,113 | 97,571 | 13,113 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 97,467 | 13,009 | 97,467 | 13,009 |
| map | retained | 100 | copied | 100 / entries | 1 | 2,515,558 | 2,427,897 | 25,155.58 | 24,278.97 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,458,083 | 2,372,321 | 24,580.83 | 23,723.21 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 122,219 | 37,761 | 4,888.76 | 1,510.44 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 131,923 | 47,465 | 5,276.92 | 1,898.60 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 182,025 | 96,263 | 182,025 | 96,263 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 99,516 | 13,754 | 99,516 | 13,754 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 552,746 | 466,984 | 17,273.31 | 14,593.25 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 587,138 | 501,376 | 18,348.06 | 15,668 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 817,528 | 731,766 | 25,547.75 | 22,867.69 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 1,497,513 | 1,409,852 | 14,975.13 | 14,098.52 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,440,775 | 1,355,013 | 14,407.75 | 13,550.13 |
| map | retained | 100 | find_first | 1 / entries | 1 | 112,162 | 27,704 | 112,162 | 27,704 |
| map | retained | 100 | find_last | 100 / entries | 1 | 187,322 | 102,864 | 1,873.22 | 1,028.64 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 147,233 | 62,775 | 2,886.92 | 1,230.88 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 187,469 | 103,011 | 1,874.69 | 1,030.11 |
| map | retained | 100 | first | 1 / calls | 1 | 112,643 | 28,185 | 112,643 | 28,185 |
| map | retained | 100 | fold | 100 / entries | 1 | 195,493 | 111,035 | 1,954.93 | 1,110.35 |
| map | retained | 100 | for_each | 100 / entries | 1 | 187,653 | 103,195 | 1,876.53 | 1,031.95 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 2,323,513 | 2,235,865 | 23,235.13 | 22,358.65 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 221,932 | 137,575 | 6,935.38 | 4,299.22 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 98,030 | 13,572 | 98,030 | 13,572 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 97,885 | 13,427 | 97,885 | 13,427 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 97,395 | 12,937 | 97,395 | 12,937 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 97,532 | 13,074 | 97,532 | 13,074 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 187,507 | 101,745 | 187,507 | 101,745 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 189,313 | 103,551 | 189,313 | 103,551 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 93,477 | 9,138 | 93,477 | 9,138 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 132,090 | 47,632 | 5,283.60 | 1,905.28 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 189,411 | 104,953 | 1,894.11 | 1,049.53 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 132,162 | 47,704 | 4,130.06 | 1,490.75 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 137,885 | 53,442 | 4,308.91 | 1,670.06 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 198,578 | 114,120 | 1,985.78 | 1,141.20 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 141,607 | 57,149 | 4,425.22 | 1,785.91 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 156,673 | 72,215 | 1,566.73 | 722.15 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 120,280 | 35,822 | 3,758.75 | 1,119.44 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 128,129 | 43,671 | 5,125.16 | 1,746.84 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 123,304 | 38,846 | 4,932.16 | 1,553.84 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 164,017 | 79,559 | 1,640.17 | 795.59 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 127,984 | 43,526 | 3,999.50 | 1,360.19 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 123,248 | 38,790 | 4,929.92 | 1,551.60 |
| map | retained | 100 | last | 1 / calls | 1 | 115,018 | 30,560 | 115,018 | 30,560 |
| map | retained | 100 | len | 1 / calls | 1 | 93,475 | 9,136 | 93,475 | 9,136 |
| map | retained | 100 | new | 1 / calls | 1 | 243,250 | 156,000 | 243,250 | 156,000 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,200 | 131,438 | 217,200 | 131,438 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,094 | 124,332 | 210,094 | 124,332 |
| map | retained | 100 | populate | 100 / entry | 1 | 2,337,169 | 2,251,735 | 23,371.69 | 22,517.35 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 186,817 | 101,055 | 186,817 | 101,055 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 188,623 | 102,861 | 188,623 | 102,861 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 142,514 | 58,056 | 5,700.56 | 2,322.24 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 136,959 | 52,501 | 5,478.36 | 2,100.04 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 128,330 | 43,887 | 5,133.20 | 1,755.48 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 123,059 | 38,601 | 4,922.36 | 1,544.04 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 141,293 | 56,850 | 5,651.72 | 2,274 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 135,985 | 51,527 | 5,439.40 | 2,061.08 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 290,409 | 204,647 | 290,409 | 204,647 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 114,544 | 28,782 | 114,544 | 28,782 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 182,589 | 96,827 | 182,589 | 96,827 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 99,447 | 13,685 | 99,447 | 13,685 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,174,275 | 4,088,513 | 41,742.75 | 40,885.13 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 963,078 | 877,316 | 30,096.19 | 27,416.12 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 125,600 | 41,142 | 3,925 | 1,285.69 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 137,661 | 53,218 | 4,301.91 | 1,663.06 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 125,114 | 40,656 | 3,909.81 | 1,270.50 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 125,104 | 40,646 | 3,909.50 | 1,270.19 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 136,763 | 52,320 | 4,273.84 | 1,635 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 136,630 | 52,187 | 4,269.69 | 1,630.84 |
| map | retained | 100 | storage | 1 / calls | 1 | 92,711 | 8,372 | 92,711 | 8,372 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 187,938 | 102,176 | 187,938 | 102,176 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 189,364 | 103,602 | 189,364 | 103,602 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,025 | 205,263 | 291,025 | 205,263 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 114,518 | 28,756 | 114,518 | 28,756 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 290,815 | 205,053 | 290,815 | 205,053 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 114,543 | 28,781 | 114,543 | 28,781 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 816,800 | 731,038 | 25,525 | 22,844.94 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 287,559 | 203,101 | 2,875.59 | 2,031.01 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 163,806 | 79,348 | 5,118.94 | 2,479.62 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 121,740 | 37,282 | 4,869.60 | 1,491.28 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 131,597 | 47,139 | 5,263.88 | 1,885.56 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 182,625 | 96,863 | 182,625 | 96,863 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 192,897 | 107,135 | 192,897 | 107,135 |
| map | retained | 100 | values_full | 100 / entries | 1 | 188,477 | 104,019 | 1,884.77 | 1,040.19 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 131,568 | 47,110 | 4,111.50 | 1,472.19 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 131,450 | 46,992 | 5,258 | 1,879.68 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 190,345 | 105,863 | 190,345 | 105,863 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,313,067 | 95,228,585 | 953.13 | 952.29 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 190,374 | 105,892 | 190,374 | 105,892 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,213,088 | 96,128,606 | 962.13 | 961.29 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,785,463,719 | 2,777,059,043 | 27,854.64 | 27,770.59 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,943,571 | 1,857,809 | 60,736.59 | 58,056.53 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 795,283 | 710,801 | 24,852.59 | 22,212.53 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 339,430 | 254,700 | 339,430 | 254,700 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 339,306 | 254,576 | 339,306 | 254,576 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 2,444,450,446 | 2,444,362,791 | 24,444.50 | 24,443.63 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,013,467,214 | 3,005,062,538 | 30,134.67 | 30,050.63 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 535,514 | 451,032 | 16,734.81 | 14,094.75 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 788,715 | 704,233 | 24,647.34 | 22,007.28 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 583,689 | 497,927 | 583,689 | 497,927 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 340,935 | 255,173 | 340,935 | 255,173 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 8,162,126 | 8,076,364 | 255,066.44 | 252,386.38 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,474,919 | 1,389,157 | 46,091.22 | 43,411.16 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,083,509 | 1,997,747 | 65,109.66 | 62,429.59 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,262,058,518 | 1,261,970,863 | 12,620.59 | 12,619.71 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,791,193,206 | 1,782,788,530 | 17,911.93 | 17,827.89 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 190,364 | 105,882 | 190,364 | 105,882 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,112,924 | 96,028,442 | 961.13 | 960.28 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,514,332 | 52,429,850 | 1,050.27 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,113,071 | 96,028,589 | 961.13 | 960.29 |
| map | retained | 100,000 | first | 1 / calls | 1 | 190,845 | 106,363 | 190,845 | 106,363 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,312,886 | 104,228,404 | 1,043.13 | 1,042.28 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,012,346 | 96,927,864 | 970.12 | 969.28 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 2,407,347,752 | 2,407,260,060 | 24,073.48 | 24,072.60 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,425,371 | 4,341,014 | 138,292.84 | 135,656.69 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 419,399 | 334,917 | 419,399 | 334,917 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 419,739 | 335,009 | 419,739 | 335,009 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 339,229 | 254,499 | 339,229 | 254,499 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 338,881 | 254,399 | 338,881 | 254,399 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 670,995 | 585,233 | 670,995 | 585,233 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 672,376 | 586,614 | 672,376 | 586,614 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,501 | 9,138 | 93,501 | 9,138 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 788,938 | 704,456 | 24,654.31 | 22,014.25 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,212,904 | 98,128,422 | 982.13 | 981.28 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 371,133 | 286,651 | 11,597.91 | 8,957.84 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,347 | 579,865 | 20,760.84 | 18,120.78 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,898,244 | 101,813,762 | 1,018.98 | 1,018.14 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 588,351 | 503,869 | 18,385.97 | 15,745.91 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,418,826 | 67,334,344 | 674.19 | 673.34 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 279,595 | 195,113 | 8,737.34 | 6,097.28 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 575,974 | 491,244 | 17,999.19 | 15,351.38 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 536,630 | 451,900 | 16,769.69 | 14,121.88 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,017,124 | 69,932,642 | 700.17 | 699.33 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,938 | 410,456 | 15,466.81 | 12,826.75 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 536,860 | 452,378 | 16,776.88 | 14,136.81 |
| map | retained | 100,000 | last | 1 / calls | 1 | 363,156 | 278,674 | 363,156 | 278,674 |
| map | retained | 100,000 | len | 1 / calls | 1 | 93,499 | 9,136 | 93,499 | 9,136 |
| map | retained | 100,000 | new | 1 / calls | 1 | 243,305 | 156,011 | 243,305 | 156,011 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 290,596 | 204,834 | 290,596 | 204,834 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,324 | 450,562 | 536,324 | 450,562 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 4,073,022,994 | 4,055,968,238 | 40,730.23 | 40,559.68 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 670,305 | 584,543 | 670,305 | 584,543 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 671,686 | 585,924 | 671,686 | 585,924 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 834,186 | 749,456 | 26,068.31 | 23,420.50 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 794,222 | 709,740 | 24,819.44 | 22,179.38 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 576,063 | 491,333 | 18,001.97 | 15,354.16 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 536,253 | 451,523 | 16,757.91 | 14,110.09 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 833,640 | 748,910 | 26,051.25 | 23,403.44 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 792,869 | 708,139 | 24,777.16 | 22,129.34 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 544,740 | 458,978 | 544,740 | 458,978 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 355,748 | 269,986 | 355,748 | 269,986 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 664,253 | 578,491 | 664,253 | 578,491 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 340,866 | 255,104 | 340,866 | 255,104 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,884,470,648 | 5,876,065,972 | 58,844.71 | 58,760.66 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,026,238 | 1,940,476 | 63,319.94 | 60,639.88 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 491,905 | 407,423 | 15,372.03 | 12,731.97 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 664,860 | 580,378 | 20,776.88 | 18,136.81 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,419 | 406,937 | 15,356.84 | 12,716.78 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,409 | 406,927 | 15,356.53 | 12,716.47 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,225 | 578,743 | 20,725.78 | 18,085.72 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 663,829 | 579,347 | 20,744.66 | 18,104.59 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 92,726 | 8,363 | 92,726 | 8,363 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 671,427 | 585,665 | 671,427 | 585,665 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 672,428 | 586,666 | 672,428 | 586,666 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 625,413 | 539,651 | 625,413 | 539,651 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,221 | 270,459 | 356,221 | 270,459 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,147 | 539,385 | 625,147 | 539,385 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 355,748 | 269,986 | 355,748 | 269,986 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,090,230 | 2,004,468 | 65,319.69 | 62,639.62 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,013,252 | 195,928,770 | 1,960.13 | 1,959.29 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 402,777 | 318,295 | 12,586.78 | 9,946.72 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 535,006 | 450,524 | 16,718.94 | 14,078.88 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 788,392 | 703,910 | 24,637.25 | 21,997.19 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 664,289 | 578,527 | 664,289 | 578,527 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 677,379 | 591,617 | 677,379 | 591,617 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,712,470 | 97,627,988 | 977.12 | 976.28 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 370,539 | 286,057 | 11,579.34 | 8,939.28 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 788,225 | 703,743 | 24,632.03 | 21,991.97 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 201,688 | 117,128 | 201,688 | 117,128 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 278,990 | 194,430 | 2,789.90 | 1,944.30 |
| map | stable | 100 | any_first | 1 / entries | 1 | 201,717 | 117,157 | 201,717 | 117,157 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 279,911 | 195,351 | 2,799.11 | 1,953.51 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,450,506 | 1,364,405 | 14,505.06 | 13,644.05 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 829,806 | 743,705 | 25,931.44 | 23,240.78 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 228,176 | 143,631 | 9,127.04 | 5,745.24 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 107,204 | 22,644 | 107,204 | 22,644 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 107,100 | 22,540 | 107,100 | 22,540 |
| map | stable | 100 | copied | 100 / entries | 1 | 2,788,556 | 2,700,556 | 27,885.56 | 27,005.56 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 2,735,164 | 2,649,063 | 27,351.64 | 26,490.63 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 212,635 | 128,075 | 8,505.40 | 5,123 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 222,163 | 137,603 | 8,886.52 | 5,504.12 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 352,047 | 265,946 | 352,047 | 265,946 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 109,528 | 23,427 | 109,528 | 23,427 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 847,161 | 761,060 | 26,473.78 | 23,783.12 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 881,553 | 795,452 | 27,548.53 | 24,857.88 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,109,622 | 1,023,521 | 34,675.69 | 31,985.03 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 1,571,653 | 1,483,653 | 15,716.53 | 14,836.53 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 1,517,092 | 1,430,991 | 15,170.92 | 14,309.91 |
| map | stable | 100 | find_first | 1 / entries | 1 | 201,707 | 117,147 | 201,707 | 117,147 |
| map | stable | 100 | find_last | 100 / entries | 1 | 279,647 | 195,087 | 2,796.47 | 1,950.87 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 238,168 | 153,608 | 4,669.96 | 3,011.92 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 279,794 | 195,234 | 2,797.94 | 1,952.34 |
| map | stable | 100 | first | 1 / calls | 1 | 202,188 | 117,628 | 202,188 | 117,628 |
| map | stable | 100 | fold | 100 / entries | 1 | 287,818 | 203,258 | 2,878.18 | 2,032.58 |
| map | stable | 100 | for_each | 100 / entries | 1 | 279,978 | 195,418 | 2,799.78 | 1,954.18 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 2,591,263 | 2,503,263 | 25,912.63 | 25,032.63 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 446,053 | 361,594 | 13,939.16 | 11,299.81 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 187,766 | 103,206 | 187,766 | 103,206 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 187,621 | 103,061 | 187,621 | 103,061 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 107,028 | 22,468 | 107,028 | 22,468 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 107,165 | 22,605 | 107,165 | 22,605 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 357,333 | 271,232 | 357,333 | 271,232 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 359,139 | 273,038 | 359,139 | 273,038 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 94,406 | 9,845 | 94,406 | 9,845 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 222,330 | 137,770 | 8,893.20 | 5,510.80 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 281,736 | 197,176 | 2,817.36 | 1,971.76 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 222,402 | 137,842 | 6,950.06 | 4,307.56 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 228,125 | 143,580 | 7,128.91 | 4,486.88 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 290,903 | 206,343 | 2,909.03 | 2,063.43 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 231,847 | 147,287 | 7,245.22 | 4,602.72 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 249,438 | 164,878 | 2,494.38 | 1,648.78 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 210,696 | 126,136 | 6,584.25 | 3,941.75 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 218,545 | 133,985 | 8,741.80 | 5,359.40 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 213,720 | 129,160 | 8,548.80 | 5,166.40 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 256,782 | 172,222 | 2,567.82 | 1,722.22 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 218,400 | 133,840 | 6,825 | 4,182.50 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 213,664 | 129,104 | 8,546.56 | 5,164.16 |
| map | stable | 100 | last | 1 / calls | 1 | 124,754 | 40,194 | 124,754 | 40,194 |
| map | stable | 100 | len | 1 / calls | 1 | 94,404 | 9,843 | 94,404 | 9,843 |
| map | stable | 100 | new | 1 / calls | 1 | 399,763 | 312,164 | 399,763 | 312,164 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,222 | 301,121 | 387,222 | 301,121 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,116 | 294,015 | 380,116 | 294,015 |
| map | stable | 100 | populate | 100 / entry | 1 | 2,598,087 | 2,512,195 | 25,980.87 | 25,121.95 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 356,643 | 270,542 | 356,643 | 270,542 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 358,449 | 272,348 | 358,449 | 272,348 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 235,505 | 150,945 | 9,420.20 | 6,037.80 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 229,950 | 145,390 | 9,198 | 5,815.60 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 218,746 | 134,201 | 8,749.84 | 5,368.04 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 213,475 | 128,915 | 8,539 | 5,156.60 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 234,284 | 149,739 | 9,371.36 | 5,989.56 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 228,976 | 144,416 | 9,159.04 | 5,776.64 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 464,592 | 378,491 | 464,592 | 378,491 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 124,556 | 38,455 | 124,556 | 38,455 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 352,518 | 266,417 | 352,518 | 266,417 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 109,459 | 23,358 | 109,459 | 23,358 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,663,072 | 4,576,971 | 46,630.72 | 45,769.71 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,201,865 | 1,115,764 | 37,558.28 | 34,867.62 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 216,016 | 131,456 | 6,750.50 | 4,108 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 227,901 | 143,356 | 7,121.91 | 4,479.88 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 215,530 | 130,970 | 6,735.31 | 4,092.81 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 215,520 | 130,960 | 6,735 | 4,092.50 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 227,003 | 142,458 | 7,093.84 | 4,451.81 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 226,870 | 142,325 | 7,089.69 | 4,447.66 |
| map | stable | 100 | storage | 1 / calls | 1 | 93,754 | 9,079 | 93,754 | 9,079 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 357,867 | 271,766 | 357,867 | 271,766 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 359,190 | 273,089 | 359,190 | 273,089 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 465,311 | 379,210 | 465,311 | 379,210 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 124,530 | 38,429 | 124,530 | 38,429 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 465,101 | 379,000 | 465,101 | 379,000 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 124,555 | 38,454 | 124,555 | 38,454 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,108,894 | 1,022,793 | 34,652.94 | 31,962.28 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 379,884 | 295,324 | 3,798.84 | 2,953.24 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 254,046 | 169,486 | 7,938.94 | 5,296.44 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 212,156 | 127,596 | 8,486.24 | 5,103.84 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 221,837 | 137,277 | 8,873.48 | 5,491.08 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 352,554 | 266,453 | 352,554 | 266,453 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 366,928 | 280,827 | 366,928 | 280,827 |
| map | stable | 100 | values_full | 100 / entries | 1 | 280,802 | 196,242 | 2,808.02 | 1,962.42 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 221,808 | 137,248 | 6,931.50 | 4,289 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 221,690 | 137,130 | 8,867.60 | 5,485.20 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 203,373 | 118,789 | 203,373 | 118,789 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,518,305 | 98,433,721 | 985.18 | 984.34 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 203,402 | 118,818 | 203,402 | 118,818 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,418,326 | 99,333,742 | 994.18 | 993.34 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,902,160,876 | 2,893,722,978 | 29,021.61 | 28,937.23 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,153,310 | 2,067,209 | 67,290.94 | 64,600.28 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 169,701 | 85,117 | 5,303.16 | 2,659.91 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 112,550 | 27,718 | 112,550 | 27,718 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 112,426 | 27,594 | 112,426 | 27,594 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 3,180,140,836 | 3,180,052,820 | 31,801.41 | 31,800.53 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 3,324,953,673 | 3,316,515,775 | 33,249.54 | 33,165.16 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 150,196 | 65,612 | 4,693.62 | 2,050.38 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 163,133 | 78,549 | 5,097.91 | 2,454.66 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 357,194 | 271,093 | 357,194 | 271,093 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 114,430 | 28,329 | 114,430 | 28,329 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 7,768,125 | 7,682,024 | 242,753.91 | 240,063.25 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 1,720,918 | 1,634,817 | 53,778.69 | 51,088.03 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 2,488,981 | 2,402,880 | 77,780.66 | 75,090 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 1,627,883,301 | 1,627,795,285 | 16,278.83 | 16,277.95 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 1,721,056,704 | 1,712,618,806 | 17,210.57 | 17,126.19 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 203,392 | 118,808 | 203,392 | 118,808 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,318,162 | 99,233,578 | 993.18 | 992.34 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,164,855 | 54,080,271 | 1,083.28 | 1,081.58 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,318,309 | 99,233,725 | 993.18 | 992.34 |
| map | stable | 100,000 | first | 1 / calls | 1 | 203,873 | 119,289 | 203,873 | 119,289 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,518,124 | 107,433,540 | 1,075.18 | 1,074.34 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,217,584 | 100,133,000 | 1,002.18 | 1,001.33 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 3,139,939,399 | 3,139,851,357 | 31,399.39 | 31,398.51 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,401,076 | 1,316,617 | 43,783.62 | 41,144.28 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 112,618 | 28,034 | 112,618 | 28,034 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 112,962 | 28,130 | 112,962 | 28,130 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 112,349 | 27,517 | 112,349 | 27,517 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 111,997 | 27,413 | 111,997 | 27,413 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 524,289 | 438,188 | 524,289 | 438,188 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 525,670 | 439,569 | 525,670 | 439,569 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,540 | 9,854 | 94,540 | 9,854 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 163,356 | 78,772 | 5,104.88 | 2,461.62 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,418,142 | 101,333,558 | 1,014.18 | 1,013.34 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 224,856 | 140,272 | 7,026.75 | 4,383.50 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 196,437 | 111,853 | 6,138.66 | 3,495.41 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,272,715 | 105,188,131 | 1,052.73 | 1,051.88 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 200,444 | 115,860 | 6,263.88 | 3,620.62 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,018,216 | 70,933,632 | 710.18 | 709.34 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 213,494 | 128,910 | 6,671.69 | 4,028.44 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 191,434 | 106,602 | 5,982.31 | 3,331.31 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 151,316 | 66,484 | 4,728.62 | 2,077.62 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,785,747 | 73,701,163 | 737.86 | 737.01 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 187,207 | 102,623 | 5,850.22 | 3,206.97 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 151,542 | 66,958 | 4,735.69 | 2,092.44 |
| map | stable | 100,000 | last | 1 / calls | 1 | 136,623 | 51,921 | 136,623 | 51,921 |
| map | stable | 100,000 | len | 1 / calls | 1 | 94,538 | 9,852 | 94,538 | 9,852 |
| map | stable | 100,000 | new | 1 / calls | 1 | 399,810 | 312,193 | 399,810 | 312,193 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,101 | 298,000 | 384,101 | 298,000 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 389,829 | 303,728 | 389,829 | 303,728 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 4,756,345,554 | 4,739,220,961 | 47,563.46 | 47,392.21 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 523,599 | 437,498 | 523,599 | 437,498 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 524,980 | 438,879 | 524,980 | 438,879 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 452,942 | 368,110 | 14,154.44 | 11,503.44 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 412,196 | 327,612 | 12,881.12 | 10,237.88 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 191,523 | 106,691 | 5,985.09 | 3,334.09 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 150,939 | 66,107 | 4,716.84 | 2,065.84 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 452,396 | 367,564 | 14,137.38 | 11,486.38 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 410,851 | 326,019 | 12,839.09 | 10,188.09 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 398,142 | 312,041 | 398,142 | 312,041 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 129,243 | 43,142 | 129,243 | 43,142 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 517,665 | 431,564 | 517,665 | 431,564 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 114,361 | 28,260 | 114,361 | 28,260 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,434,906,148 | 6,426,468,250 | 64,349.06 | 64,264.68 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,333,023 | 2,246,922 | 72,906.97 | 70,216.31 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 184,175 | 99,591 | 5,755.47 | 3,112.22 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 196,954 | 112,370 | 6,154.81 | 3,511.56 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 183,689 | 99,105 | 5,740.28 | 3,097.03 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 183,679 | 99,095 | 5,739.97 | 3,096.72 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 195,315 | 110,731 | 6,103.59 | 3,460.34 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 195,923 | 111,339 | 6,122.59 | 3,479.34 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 93,765 | 9,079 | 93,765 | 9,079 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 524,824 | 438,723 | 524,824 | 438,723 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 525,722 | 439,621 | 525,722 | 439,621 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 398,922 | 312,821 | 398,922 | 312,821 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 129,720 | 43,619 | 129,720 | 43,619 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 398,652 | 312,551 | 398,652 | 312,551 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 129,243 | 43,142 | 129,243 | 43,142 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,495,462 | 2,409,361 | 77,983.19 | 75,292.53 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,218,490 | 199,133,906 | 1,992.18 | 1,991.34 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 256,500 | 171,916 | 8,015.62 | 5,372.38 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 149,688 | 65,104 | 4,677.75 | 2,034.50 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 162,810 | 78,226 | 5,087.81 | 2,444.56 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 517,701 | 431,600 | 517,701 | 431,600 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 698,380 | 612,279 | 698,380 | 612,279 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,917,708 | 100,833,124 | 1,009.18 | 1,008.33 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 224,262 | 139,678 | 7,008.19 | 4,364.94 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 162,643 | 78,059 | 5,082.59 | 2,439.34 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 213,399 | 128,821 | 6,668.72 | 4,025.66 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 97,710 | 13,239 | 97,710 | 13,239 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 97,530 | 13,183 | 97,530 | 13,183 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 378,500 | 292,699 | 11,828.12 | 9,146.84 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 181,945 | 96,245 | 181,945 | 96,245 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 228,716 | 144,138 | 7,147.38 | 4,504.31 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 97,815 | 13,344 | 97,815 | 13,344 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 98,038 | 13,691 | 98,038 | 13,691 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 237,602 | 153,255 | 2,376.02 | 1,532.55 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 236,205 | 151,858 | 2,362.05 | 1,518.58 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 932,151 | 845,854 | 29,129.72 | 26,432.94 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 197,229 | 111,166 | 197,229 | 111,166 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 92,911 | 8,803 | 92,911 | 8,803 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 109,852 | 25,505 | 109,852 | 25,505 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 142,184 | 57,837 | 4,443.25 | 1,807.41 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 186,087 | 101,740 | 1,860.87 | 1,017.40 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 237,663 | 153,316 | 2,376.63 | 1,533.16 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 184,734 | 100,387 | 1,847.34 | 1,003.87 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 236,179 | 151,832 | 2,361.79 | 1,518.32 |
| node-store | retained | 100 | len | 1 / call | 1 | 92,920 | 8,812 | 92,920 | 8,812 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 2,623,704 | 2,537,855 | 26,237.04 | 25,378.55 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,519,816 | 2,434,015 | 78,744.25 | 76,062.97 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 125,556 | 39,711 | 125,556 | 39,711 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 325,465 | 239,765 | 325,465 | 239,765 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 108,943 | 24,596 | 108,943 | 24,596 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 241,940 | 157,454 | 241,940 | 157,454 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 232,596 | 147,984 | 232,596 | 147,984 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 215,652 | 131,305 | 2,156.52 | 1,313.05 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 257,342 | 172,995 | 2,573.42 | 1,729.95 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 230,485 | 145,873 | 230,485 | 145,873 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 89,625 | 5,517 | 89,625 | 5,517 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,416,936 | 4,332,221 | 138,029.25 | 135,381.91 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 259,576 | 174,842 | 259,576 | 174,842 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 339,567 | 254,852 | 339,567 | 254,852 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 9,064,830 | 8,978,758 | 283,275.94 | 280,586.19 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 584,038 | 497,980 | 584,038 | 497,980 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,432,253 | 6,347,538 | 201,007.91 | 198,360.56 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 259,681 | 174,947 | 259,681 | 174,947 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 420,066 | 335,351 | 420,066 | 335,351 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,771,368 | 149,686,653 | 1,497.71 | 1,496.87 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,771,198 | 148,686,483 | 1,487.71 | 1,486.86 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 1,590,532 | 1,504,463 | 49,704.12 | 47,014.47 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 855,273 | 768,852 | 855,273 | 768,852 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 93,407 | 9,045 | 93,407 | 9,045 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 277,508 | 192,793 | 277,508 | 192,793 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 459,163 | 374,448 | 14,348.84 | 11,701.50 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,290,845 | 97,206,130 | 972.91 | 972.06 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,771,429 | 149,686,714 | 1,497.71 | 1,496.87 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,291,153 | 96,206,438 | 962.91 | 962.06 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,771,172 | 148,686,457 | 1,487.71 | 1,486.86 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 93,416 | 9,054 | 93,416 | 9,054 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 2,806,428,494 | 2,789,606,274 | 28,064.28 | 27,896.06 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,552,825 | 24,466,753 | 767,275.78 | 764,586.03 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 287,822 | 201,735 | 287,822 | 201,735 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,738,210 | 1,652,152 | 1,738,210 | 1,652,152 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 276,708 | 191,993 | 276,708 | 191,993 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 495,713 | 411,112 | 495,713 | 411,112 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 571,573 | 486,858 | 571,573 | 486,858 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,712,890 | 134,628,175 | 1,347.13 | 1,346.28 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,330,733 | 175,246,018 | 1,753.31 | 1,752.46 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 322,135 | 237,420 | 322,135 | 237,420 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 90,121 | 5,759 | 90,121 | 5,759 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 434,200 | 349,379 | 13,568.75 | 10,918.09 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 107,104 | 22,520 | 107,104 | 22,520 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 107,677 | 22,856 | 107,677 | 22,856 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 685,492 | 599,318 | 21,421.62 | 18,728.69 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 352,451 | 266,277 | 352,451 | 266,277 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 452,813 | 367,992 | 14,150.41 | 11,499.75 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 107,207 | 22,634 | 107,207 | 22,634 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 108,036 | 23,215 | 108,036 | 23,215 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 331,798 | 246,977 | 3,317.98 | 2,469.77 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 330,396 | 245,575 | 3,303.96 | 2,455.75 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 1,212,149 | 1,125,719 | 37,879.66 | 35,178.72 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 366,849 | 280,556 | 366,849 | 280,556 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 93,829 | 9,490 | 93,829 | 9,490 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 119,981 | 35,160 | 119,981 | 35,160 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 232,396 | 147,575 | 7,262.38 | 4,611.72 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 280,083 | 195,262 | 2,800.83 | 1,952.62 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 331,859 | 247,038 | 3,318.59 | 2,470.38 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 278,719 | 193,898 | 2,787.19 | 1,938.98 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 330,370 | 245,549 | 3,303.70 | 2,455.49 |
| node-store | stable | 100 | len | 1 / call | 1 | 93,838 | 9,499 | 93,838 | 9,499 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 2,848,939 | 2,762,763 | 28,489.39 | 27,627.63 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,854,253 | 2,768,079 | 89,195.41 | 86,502.47 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 135,327 | 49,143 | 135,327 | 49,143 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 499,935 | 413,761 | 499,935 | 413,761 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 118,795 | 33,974 | 118,795 | 33,974 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 349,751 | 264,908 | 349,751 | 264,908 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 330,401 | 245,458 | 330,401 | 245,458 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 319,583 | 234,762 | 3,195.83 | 2,347.62 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 374,262 | 289,441 | 3,742.62 | 2,894.41 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 320,705 | 235,762 | 320,705 | 235,762 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 90,423 | 6,084 | 90,423 | 6,084 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 669,540 | 584,625 | 20,923.12 | 18,269.53 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 112,696 | 27,749 | 112,696 | 27,749 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 112,997 | 27,906 | 112,997 | 27,906 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 5,797,668 | 5,711,358 | 181,177.12 | 178,479.94 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 357,614 | 271,186 | 357,614 | 271,186 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 688,153 | 603,238 | 21,504.78 | 18,851.19 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 113,046 | 27,975 | 113,046 | 27,975 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 113,710 | 28,619 | 113,710 | 28,619 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,757,304 | 154,672,213 | 1,547.57 | 1,546.72 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,756,924 | 153,671,833 | 1,537.57 | 1,536.72 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 1,981,830 | 1,895,529 | 61,932.19 | 59,235.28 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 945,997 | 859,216 | 945,997 | 859,216 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 94,528 | 9,843 | 94,528 | 9,843 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 130,914 | 45,823 | 130,914 | 45,823 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 314,129 | 229,038 | 9,816.53 | 7,157.44 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,727,316 | 101,642,225 | 1,017.27 | 1,016.42 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,757,365 | 154,672,274 | 1,547.57 | 1,546.72 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,726,978 | 100,641,887 | 1,007.27 | 1,006.42 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,756,898 | 153,671,807 | 1,537.57 | 1,536.72 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 94,537 | 9,852 | 94,537 | 9,852 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 3,564,830,550 | 3,547,953,088 | 35,648.31 | 35,479.53 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,332,154 | 23,245,844 | 729,129.81 | 726,432.62 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 141,792 | 55,391 | 141,792 | 55,391 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,851,256 | 1,764,828 | 1,851,256 | 1,764,828 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 130,083 | 44,992 | 130,083 | 44,992 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 436,935 | 352,102 | 436,935 | 352,102 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 414,240 | 329,293 | 414,240 | 329,293 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 152,280,597 | 152,195,506 | 1,522.81 | 1,521.96 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 214,077,704 | 213,992,613 | 2,140.78 | 2,139.93 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 339,249 | 254,302 | 339,249 | 254,302 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 91,144 | 6,459 | 91,144 | 6,459 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 5,875,364 | 5,789,602 | 58,753.64 | 57,896.02 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,229,988 | 2,144,610 | 69,687.12 | 67,019.06 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 175,250 | 90,898 | 175,250 | 90,898 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 174,522 | 90,170 | 174,522 | 90,170 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 179,371 | 95,008 | 59,790.33 | 31,669.33 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 184,937 | 100,466 | 184,937 | 100,466 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 409,830 | 325,258 | 15,762.69 | 12,509.92 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,750 | 302,051 | 19,337.50 | 15,102.55 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 333,959 | 249,387 | 22,263.93 | 16,625.80 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 431,075 | 346,723 | 4,310.75 | 3,467.23 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 356,694 | 272,342 | 3,566.94 | 2,723.42 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 342,259 | 256,881 | 342,259 | 256,881 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 196,273 | 111,921 | 196,273 | 111,921 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 252,867 | 168,515 | 7,902.09 | 5,266.09 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 175,276 | 90,924 | 175,276 | 90,924 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 228,707 | 144,355 | 7,147.09 | 4,511.09 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 174,521 | 90,169 | 174,521 | 90,169 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 340,153 | 254,775 | 340,153 | 254,775 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,531,649 | 1,446,271 | 47,864.03 | 45,195.97 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,729 | 298,351 | 383,729 | 298,351 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 93,375 | 9,023 | 93,375 | 9,023 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 435,722 | 351,370 | 4,357.22 | 3,513.70 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 270,550 | 186,198 | 8,454.69 | 5,818.69 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 431,359 | 347,007 | 4,313.59 | 3,470.07 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 428,834 | 344,482 | 4,288.34 | 3,444.82 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 192,571 | 108,219 | 192,571 | 108,219 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 93,362 | 9,010 | 93,362 | 9,010 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 176,783 | 92,431 | 176,783 | 92,431 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 174,099 | 89,747 | 174,099 | 89,747 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 278,506 | 194,268 | 8,703.31 | 6,070.88 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 319,277 | 234,925 | 13,303.21 | 9,788.54 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,996,117 | 2,910,516 | 29,961.17 | 29,105.16 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 552,342 | 467,990 | 5,523.42 | 4,679.90 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 212,176 | 127,824 | 212,176 | 127,824 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 318,175 | 233,937 | 9,942.97 | 7,310.53 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 339,440 | 254,062 | 339,440 | 254,062 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 383,016 | 297,638 | 383,016 | 297,638 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 354,890 | 270,538 | 14,195.60 | 10,821.52 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 358,286 | 274,048 | 14,331.44 | 10,961.92 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 372,966 | 287,588 | 372,966 | 287,588 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 176,539 | 91,161 | 176,539 | 91,161 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 92,721 | 8,369 | 92,721 | 8,369 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 342,246 | 256,868 | 342,246 | 256,868 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 385,077 | 299,699 | 385,077 | 299,699 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 375,062 | 289,684 | 375,062 | 289,684 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,794 | 90,416 | 175,794 | 90,416 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 432,205 | 347,853 | 4,322.05 | 3,478.53 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 428,518 | 344,166 | 4,285.18 | 3,441.66 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 357,060 | 272,708 | 3,570.60 | 2,727.08 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 355,618 | 271,266 | 3,556.18 | 2,712.66 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 10,252,095,965 | 10,243,691,289 | 102,520.96 | 102,436.91 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 7,774,046 | 7,688,668 | 242,938.94 | 240,270.88 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 336,819 | 252,456 | 336,819 | 252,456 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 256,091 | 171,728 | 256,091 | 171,728 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 178,873 | 94,765 | 59,624.33 | 31,588.33 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 184,813 | 100,342 | 184,813 | 100,342 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 410,831 | 326,105 | 15,801.19 | 12,542.50 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 386,318 | 301,592 | 19,315.90 | 15,079.60 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 333,809 | 249,462 | 22,253.93 | 16,630.80 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 278,904,960 | 278,820,621 | 2,789.05 | 2,788.21 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,105,272 | 182,020,933 | 1,821.05 | 1,820.21 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 506,535 | 421,157 | 506,535 | 421,157 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 383,351 | 298,999 | 383,351 | 298,999 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,062,668 | 3,978,430 | 126,958.38 | 124,325.94 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 336,830 | 252,491 | 336,830 | 252,491 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 358,508 | 274,270 | 11,203.38 | 8,570.94 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 256,075 | 171,736 | 256,075 | 171,736 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 502,871 | 417,493 | 502,871 | 417,493 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,289,897 | 2,204,519 | 71,559.28 | 68,891.22 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 626,599 | 541,221 | 626,599 | 541,221 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 93,491 | 9,152 | 93,491 | 9,152 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,604,701 | 283,520,362 | 2,836.05 | 2,835.20 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,464,602 | 2,380,263 | 77,018.81 | 74,383.22 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 278,905,038 | 278,820,699 | 2,789.05 | 2,788.21 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,804,819 | 276,720,480 | 2,768.05 | 2,767.20 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 372,597 | 288,258 | 372,597 | 288,258 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 93,478 | 9,139 | 93,478 | 9,139 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 338,245 | 253,882 | 338,245 | 253,882 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 255,672 | 171,309 | 255,672 | 171,309 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,173 | 156,910 | 244,173 | 156,910 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,465,369 | 2,381,017 | 77,042.78 | 74,406.78 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,910,098 | 2,825,746 | 90,940.56 | 88,304.56 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 5,288,113,888 | 5,271,352,730 | 52,881.14 | 52,713.53 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,000,882 | 9,916,519 | 39,065.95 | 38,736.40 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 101,523 | 17,184 | 101,523 | 17,184 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,898 | 2,569,546 | 82,934.31 | 80,298.31 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 502,158 | 416,780 | 502,158 | 416,780 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 625,886 | 540,508 | 625,886 | 540,508 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,913,959 | 2,829,596 | 91,061.22 | 88,424.88 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,917,515 | 2,833,163 | 91,172.34 | 88,536.34 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 626,286 | 540,908 | 626,286 | 540,908 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 260,168 | 174,790 | 260,168 | 174,790 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 92,717 | 8,378 | 92,717 | 8,378 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 506,522 | 421,144 | 506,522 | 421,144 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 629,505 | 544,127 | 629,505 | 544,127 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 629,940 | 544,562 | 629,940 | 544,562 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,352 | 171,974 | 257,352 | 171,974 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,504,284 | 280,419,945 | 2,805.04 | 2,804.20 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,804,503 | 276,720,164 | 2,768.05 | 2,767.20 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,105,432 | 182,021,093 | 1,821.05 | 1,820.21 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,504,796 | 181,420,457 | 1,815.05 | 1,814.20 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 6,522,623 | 6,436,511 | 65,226.23 | 64,365.11 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 2,442,663 | 2,356,935 | 76,333.22 | 73,654.22 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 101,722 | 17,268 | 101,722 | 17,268 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 100,835 | 16,381 | 100,835 | 16,381 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,144 | 96,559 | 60,381.33 | 32,186.33 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 189,723 | 105,030 | 189,723 | 105,030 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 507,355 | 422,481 | 19,513.65 | 16,249.27 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 479,877 | 394,879 | 23,993.85 | 19,743.95 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 425,929 | 340,840 | 28,395.27 | 22,722.67 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 453,292 | 368,838 | 4,532.92 | 3,688.38 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 378,911 | 294,457 | 3,789.11 | 2,944.57 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 351,423 | 265,695 | 351,423 | 265,695 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 122,749 | 38,295 | 122,749 | 38,295 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 332,689 | 248,235 | 10,396.53 | 7,757.34 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 101,752 | 17,298 | 101,752 | 17,298 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 303,441 | 218,987 | 9,482.53 | 6,843.34 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 100,838 | 16,384 | 100,838 | 16,384 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 346,951 | 261,223 | 346,951 | 261,223 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,584,307 | 1,498,579 | 49,509.59 | 46,830.59 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,728 | 303,000 | 388,728 | 303,000 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 94,418 | 9,730 | 94,418 | 9,730 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 457,939 | 373,485 | 4,579.39 | 3,734.85 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 281,955 | 197,501 | 8,811.09 | 6,171.91 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 453,576 | 369,122 | 4,535.76 | 3,691.22 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 451,051 | 366,597 | 4,510.51 | 3,665.97 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 119,047 | 34,593 | 119,047 | 34,593 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 94,405 | 9,717 | 94,405 | 9,717 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 103,259 | 18,805 | 103,259 | 18,805 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 100,416 | 15,962 | 100,416 | 15,962 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 405,486 | 317,887 | 405,486 | 317,887 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 290,041 | 205,571 | 9,063.78 | 6,424.09 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 329,233 | 244,649 | 13,718.04 | 10,193.71 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,045,548 | 2,959,489 | 30,455.48 | 29,594.89 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 596,415 | 511,961 | 5,964.15 | 5,119.61 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 138,022 | 53,568 | 138,022 | 53,568 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 329,270 | 244,800 | 10,289.69 | 7,650 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 346,238 | 260,510 | 346,238 | 260,510 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 388,015 | 302,287 | 388,015 | 302,287 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 365,054 | 280,600 | 14,602.16 | 11,224 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 368,497 | 283,913 | 14,739.88 | 11,356.52 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 381,479 | 295,751 | 381,479 | 295,751 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 103,271 | 17,543 | 103,271 | 17,543 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 93,764 | 9,076 | 93,764 | 9,076 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 351,410 | 265,682 | 351,410 | 265,682 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,283 | 306,555 | 392,283 | 306,555 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 385,941 | 300,213 | 385,941 | 300,213 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,526 | 16,798 | 102,526 | 16,798 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 454,422 | 369,968 | 4,544.22 | 3,699.68 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 450,735 | 366,281 | 4,507.35 | 3,662.81 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 379,277 | 294,823 | 3,792.77 | 2,948.23 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 377,835 | 293,381 | 3,778.35 | 2,933.81 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,366,204,787 | 11,357,765,811 | 113,662.05 | 113,577.66 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 8,368,573 | 8,282,845 | 261,517.91 | 258,838.91 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 105,701 | 21,236 | 105,701 | 21,236 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 104,814 | 20,349 | 104,814 | 20,349 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 180,852 | 96,436 | 60,284 | 32,145.33 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 269,595 | 184,902 | 269,595 | 184,902 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 590,810 | 505,890 | 22,723.46 | 19,457.31 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 561,582 | 476,883 | 28,079.10 | 23,844.15 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 507,207 | 422,389 | 33,813.80 | 28,159.27 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 295,676,620 | 295,592,179 | 2,956.77 | 2,955.92 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 198,876,932 | 198,792,491 | 1,988.77 | 1,987.92 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 520,511 | 434,783 | 520,511 | 434,783 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 152,233 | 67,779 | 152,233 | 67,779 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 539,482 | 455,142 | 16,858.81 | 14,223.19 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 105,712 | 21,271 | 105,712 | 21,271 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 590,234 | 505,894 | 18,444.81 | 15,809.19 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 104,798 | 20,357 | 104,798 | 20,357 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 352,075 | 266,347 | 352,075 | 266,347 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 2,341,599 | 2,255,989 | 73,174.97 | 70,499.66 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 634,004 | 548,276 | 634,004 | 548,276 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 94,534 | 9,859 | 94,534 | 9,859 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 300,376,361 | 300,291,920 | 3,003.76 | 3,002.92 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 318,413 | 233,972 | 9,950.41 | 7,311.62 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 295,676,698 | 295,592,257 | 2,956.77 | 2,955.92 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 293,576,479 | 293,492,038 | 2,935.76 | 2,934.92 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 141,479 | 57,038 | 141,479 | 57,038 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 94,521 | 9,846 | 94,521 | 9,846 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 107,123 | 22,658 | 107,123 | 22,658 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 104,391 | 19,926 | 104,391 | 19,926 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 405,490 | 317,891 | 405,490 | 317,891 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 319,310 | 234,726 | 9,978.44 | 7,335.19 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 526,172 | 441,588 | 16,442.88 | 13,799.62 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 5,689,719,862 | 5,672,915,384 | 56,897.20 | 56,729.15 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,530,071 | 2,445,606 | 9,883.09 | 9,553.15 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 102,765 | 18,090 | 102,765 | 18,090 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,719 | 343,021 | 13,366.22 | 10,719.41 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 351,362 | 265,634 | 351,362 | 265,634 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 633,291 | 547,563 | 633,291 | 547,563 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 602,756 | 518,291 | 18,836.12 | 16,196.59 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 613,777 | 529,079 | 19,180.53 | 16,533.72 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 716,641 | 630,913 | 716,641 | 630,913 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 109,066 | 23,338 | 109,066 | 23,338 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 93,760 | 9,085 | 93,760 | 9,085 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 520,498 | 434,770 | 520,498 | 434,770 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 721,523 | 635,795 | 721,523 | 635,795 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 725,307 | 639,579 | 725,307 | 639,579 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,490 | 20,762 | 106,490 | 20,762 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 297,275,944 | 297,191,503 | 2,972.76 | 2,971.92 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 293,576,163 | 293,491,722 | 2,935.76 | 2,934.92 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 198,877,092 | 198,792,651 | 1,988.77 | 1,987.93 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 198,276,456 | 198,192,015 | 1,982.76 | 1,981.92 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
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
| hash-map | retained | 100,000 | all_false | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | all_true | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | any_false | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | any_true | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 23,552 (-6,292,480) |
| hash-map | retained | 100,000 | clear_step32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | retained | 100,000 | find_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | find_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | fold_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | for_each_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | get_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-map | retained | 100,000 | insert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | is_empty | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | iter_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | keys_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | len | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | new_empty | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,544 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 24,444,928 (6,291,456) | 65,536 → 65,536 (0) | 19,200 → 6,316,032 (6,296,832) |
| hash-map | retained | 100,000 | put_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | put_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | storage | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | swap_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | take_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | take_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | retained | 100,000 | try_next_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | values_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 6,316,032 → 6,316,032 (0) |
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
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 23,552 (-6,292,480) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,340,608 (24,576) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,544 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 7,667,712 (6,291,456) | 19,200 → 6,316,032 (6,296,832) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,328,320 (12,288) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 6,316,032 → 6,316,032 (0) |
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

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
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
| `Iterator::collect` | map/collect_seek75_page32 |
| `Iterator::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32, map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32, map/keys_full, map/keys_prefix32, map/keys_rev_full, map/keys_rev_prefix32, map/values_full, map/values_prefix32 |
| `Iterator::try_fold` | deque/iter_try_fold_full, map/try_fold_full, map/try_fold_prefix32 |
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
| `SequenceIter::next` | deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_full, deque/iter_prefix32, deque/iter_try_fold_full |
| `SequenceIter::read_page` | deque/iter_read_page32 |
| `SequenceIter::remaining` | deque/iter_read_page32, deque/iter_remaining |
| `SequenceIter::size_hint` | deque/iter_size_hint |
| `SequenceIter::try_next` | deque/iter_try_next32 |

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
- Runner: `ce03990df38bb87586fa003e54721f078957ac32d97a2917ade2cd578191182a`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `6f5a2b8c858144ab77042f1772e816143160d2472bc331a4c8333f0a73e5d414` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [cell-retained](artifacts/cell-retained.wasm) | 982,704 | `8ccf7ec039da56692a24d24562f08973c538822cecee876bc0cdc306674a1aa1` |
| [cell-stable](artifacts/cell-stable.wasm) | 982,749 | `2026883e6b24d0ebdc9c96b2c1330e4a723a632acb2abe8bcc5bd92ccda079e9` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,031,963 | `490cc40ee53fba2fa73666ef4c15d9f05afa7e78fb1299352c5998f1bf7eef97` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,032,008 | `cafc5c14d9040f838a25824497f71eafca19a0aa4ca0a21e1e66afcc507dea3b` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,098,963 | `3d7e6974c9a0fe08a2a957beca611f1924057d2996597d57792be9e3aac64993` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,099,016 | `ce712623b561607c4f564066b6703cf55554771e85b7e174da836e2d8b3c6405` |
| [map-retained](artifacts/map-retained.wasm) | 1,262,025 | `15d779fe2fab4f99b2d159c71fdcd79197773e1648457e899a0a88089cbbf7fd` |
| [map-stable](artifacts/map-stable.wasm) | 1,261,011 | `bc10e98fa837cc88b0105a4428cb9fab58b025f1e3c59cb018138fb4f106fe89` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,097,188 | `618a9c7da5abd17db0b537039fd2c6f07c88fe7248ba525d0ad1b77bf54eab43` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,097,243 | `5757933af274a5b620190ccee577b3fb5dedbc2da4341a95cc15834b548a6919` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,091,964 | `bb82e5ae32576eb041ce0ad7162849abb1f71cc08576a1326852d3b539d617f0` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,092,017 | `37c1b9afe8baffd1980d7e0ffe5d91f60b85514e9576609c25f6f47523515766` |
