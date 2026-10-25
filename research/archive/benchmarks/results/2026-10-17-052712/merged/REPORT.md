# cdk-rsx collection API benchmark — 2026-10-17 05:31:00 UTC

Focused configuration (complete for the selected cases): 2,940 cases, 2,940 verified samples, 10,634 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 323,976 | 238,458 | 10,124.25 | 7,451.81 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 179,000 | 93,482 | 179,000 | 93,482 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 95,341 | 10,451 | 95,341 | 10,451 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 171,790 | 86,900 | 5,368.44 | 2,715.62 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 97,264 | 12,374 | 97,264 | 12,374 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 95,569 | 10,679 | 95,569 | 10,679 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 95,223 | 10,333 | 95,223 | 10,333 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 123,171 | 38,281 | 2,415.12 | 750.61 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 148,100 | 63,210 | 1,481 | 632.10 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,164 | 38,274 | 2,414.98 | 750.47 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 148,093 | 63,203 | 1,480.93 | 632.03 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,193 | 38,303 | 2,415.55 | 751.04 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,122 | 63,232 | 1,481.22 | 632.32 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 96,087 | 11,197 | 96,087 | 11,197 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,747 | 27,857 | 3,523.34 | 870.53 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 146,433 | 61,543 | 1,464.33 | 615.43 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,210 | 27,320 | 3,506.56 | 853.75 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,239 | 17,349 | 3,194.97 | 542.16 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 97,003 | 12,113 | 97,003 | 12,113 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 96,718 | 11,828 | 96,718 | 11,828 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 146,087 | 61,197 | 1,460.87 | 611.97 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,166 | 27,276 | 3,505.19 | 852.38 |
| append-log | retained | 100 | len | 1 / call | 1 | 95,232 | 10,342 | 95,232 | 10,342 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 95,341 | 10,451 | 95,341 | 10,451 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 659,393 | 573,995 | 6,593.93 | 5,739.95 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 216,293 | 130,775 | 2,162.93 | 1,307.75 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 188,470 | 102,952 | 5,889.69 | 3,217.25 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 95,355 | 9,837 | 95,355 | 9,837 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 178,626 | 93,108 | 178,626 | 93,108 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 94,942 | 10,052 | 94,942 | 10,052 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 101,892 | 17,002 | 3,184.12 | 531.31 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 98,454 | 13,564 | 12,306.75 | 1,695.50 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 485,263 | 399,745 | 15,164.47 | 12,492.03 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 348,992 | 263,474 | 348,992 | 263,474 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 95,341 | 10,451 | 95,341 | 10,451 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,906 | 263,016 | 10,872.06 | 8,219.25 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,626 | 92,736 | 177,626 | 92,736 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,569 | 10,679 | 95,569 | 10,679 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,742,543 | 2,657,653 | 548.40 | 531.42 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,387,262 | 5,302,372 | 538.73 | 530.24 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,742,536 | 2,657,646 | 548.40 | 531.42 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,387,255 | 5,302,365 | 538.73 | 530.24 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,742,565 | 2,657,675 | 548.40 | 531.43 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,387,284 | 5,302,394 | 538.73 | 530.24 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,087 | 11,197 | 96,087 | 11,197 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,109 | 108,219 | 6,034.66 | 3,381.84 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,296,495 | 5,211,605 | 529.65 | 521.16 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,210 | 27,320 | 3,506.56 | 853.75 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,514 | 97,624 | 5,703.56 | 3,050.75 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,365 | 92,475 | 177,365 | 92,475 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 177,080 | 92,190 | 177,080 | 92,190 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,187,249 | 5,102,359 | 518.72 | 510.24 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,528 | 107,638 | 6,016.50 | 3,363.69 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 95,352 | 10,462 | 95,352 | 10,462 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 95,341 | 10,451 | 95,341 | 10,451 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 52,637,298 | 50,929,460 | 5,263.73 | 5,092.95 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 270,544 | 185,026 | 1,056.81 | 722.76 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 191,451 | 105,933 | 5,982.84 | 3,310.41 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 95,355 | 9,837 | 95,355 | 9,837 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 178,626 | 93,108 | 178,626 | 93,108 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 94,942 | 10,052 | 94,942 | 10,052 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,167 | 97,277 | 5,692.72 | 3,039.91 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 178,454 | 93,564 | 22,306.75 | 11,695.50 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 645,663 | 560,145 | 20,176.97 | 17,504.53 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 339,000 | 253,482 | 339,000 | 253,482 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 95,341 | 10,451 | 95,341 | 10,451 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,398,766 | 1,313,876 | 43,711.44 | 41,058.62 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,988 | 173,098 | 257,988 | 173,098 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,569 | 10,679 | 95,569 | 10,679 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,310,669 | 26,225,779 | 526.20 | 524.51 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,603,096 | 52,518,206 | 526.03 | 525.18 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,310,662 | 26,225,772 | 526.20 | 524.50 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,603,089 | 52,518,199 | 526.03 | 525.18 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,310,691 | 26,225,801 | 526.20 | 524.51 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,603,118 | 52,518,228 | 526.03 | 525.18 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,087 | 11,197 | 96,087 | 11,197 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,471 | 188,581 | 8,545.97 | 5,893.16 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,702,329 | 51,617,439 | 517.02 | 516.17 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,210 | 27,320 | 3,506.56 | 853.75 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,434 | 177,544 | 8,201.06 | 5,548.25 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,727 | 172,837 | 257,727 | 172,837 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,442 | 172,552 | 257,442 | 172,552 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,603,083 | 50,518,193 | 506.03 | 505.18 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,890 | 188,000 | 8,527.81 | 5,875 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 95,352 | 10,462 | 95,352 | 10,462 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 95,341 | 10,451 | 95,341 | 10,451 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 556,465,680 | 539,729,202 | 5,564.66 | 5,397.29 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 353,920 | 268,402 | 1,382.50 | 1,048.45 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 271,873 | 186,355 | 8,496.03 | 5,823.59 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 95,355 | 9,837 | 95,355 | 9,837 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 178,626 | 93,108 | 178,626 | 93,108 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 94,942 | 10,052 | 94,942 | 10,052 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,087 | 177,197 | 8,190.22 | 5,537.41 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 178,454 | 93,564 | 22,306.75 | 11,695.50 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 479,064 | 393,210 | 14,970.75 | 12,287.81 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 339,723 | 253,983 | 339,723 | 253,983 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 96,063 | 10,951 | 96,063 | 10,951 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 252,318 | 167,092 | 7,884.94 | 5,221.62 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 177,913 | 92,801 | 177,913 | 92,801 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 96,291 | 11,179 | 96,291 | 11,179 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 96,056 | 10,944 | 96,056 | 10,944 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 208,882 | 123,770 | 4,095.73 | 2,426.86 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 238,770 | 153,658 | 2,387.70 | 1,536.58 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,875 | 123,763 | 4,095.59 | 2,426.73 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,763 | 153,651 | 2,387.63 | 1,536.51 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,900 | 123,779 | 4,096.08 | 2,427.04 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,788 | 153,667 | 2,387.88 | 1,536.67 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 176,946 | 91,720 | 176,946 | 91,720 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,726 | 111,500 | 6,147.69 | 3,484.38 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 237,328 | 152,102 | 2,373.28 | 1,521.02 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,277 | 111,051 | 6,133.66 | 3,470.34 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,755 | 99,535 | 5,773.59 | 3,110.47 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 177,549 | 92,437 | 177,549 | 92,437 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 177,489 | 92,263 | 177,489 | 92,263 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,757 | 151,645 | 2,367.57 | 1,516.45 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,145 | 110,919 | 6,129.53 | 3,466.22 |
| append-log | stable | 100 | len | 1 / call | 1 | 96,065 | 10,953 | 96,065 | 10,953 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 96,063 | 10,951 | 96,063 | 10,951 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 794,514 | 708,780 | 7,945.14 | 7,087.80 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 373,545 | 287,805 | 3,735.45 | 2,878.05 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 348,257 | 262,517 | 10,883.03 | 8,203.66 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 96,259 | 10,519 | 96,259 | 10,519 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 339,349 | 253,609 | 339,349 | 253,609 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 95,889 | 10,663 | 95,889 | 10,663 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,408 | 99,188 | 5,762.75 | 3,099.62 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,243 | 94,030 | 22,405.38 | 11,753.75 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 640,124 | 554,270 | 20,003.88 | 17,320.94 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 508,742 | 422,888 | 508,742 | 422,888 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 96,288 | 11,062 | 96,288 | 11,062 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,775 | 259,549 | 10,774.22 | 8,110.91 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,412 | 93,186 | 178,412 | 93,186 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,516 | 11,290 | 96,516 | 11,290 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 96,290 | 11,064 | 96,290 | 11,064 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,324,777 | 3,239,551 | 664.82 | 647.78 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,390,665 | 6,305,439 | 639.07 | 630.54 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,324,770 | 3,239,544 | 664.82 | 647.78 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,390,658 | 6,305,432 | 639.07 | 630.54 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,324,574 | 3,239,462 | 664.78 | 647.76 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,390,462 | 6,305,350 | 639.05 | 630.53 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 176,946 | 91,720 | 176,946 | 91,720 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 277,000 | 191,774 | 8,656.25 | 5,992.94 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,299,898 | 6,214,672 | 629.99 | 621.47 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,277 | 111,051 | 6,133.66 | 3,470.34 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,435 | 179,209 | 8,263.59 | 5,600.28 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 178,048 | 92,822 | 178,048 | 92,822 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,763 | 92,537 | 177,763 | 92,537 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,190,652 | 6,105,426 | 619.07 | 610.54 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,419 | 191,193 | 8,638.09 | 5,974.78 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 96,299 | 11,073 | 96,299 | 11,073 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 96,288 | 11,062 | 96,288 | 11,062 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 52,743,460 | 51,028,562 | 5,274.35 | 5,102.86 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 423,406 | 337,552 | 1,653.93 | 1,318.56 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 350,963 | 265,109 | 10,967.59 | 8,284.66 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 96,484 | 10,630 | 96,484 | 10,630 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 339,574 | 253,720 | 339,574 | 253,720 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 95,889 | 10,663 | 95,889 | 10,663 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,088 | 178,862 | 8,252.75 | 5,589.44 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,358 | 94,246 | 22,419.75 | 11,780.75 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 640,436 | 554,582 | 20,013.62 | 17,330.69 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 419,948 | 334,094 | 419,948 | 334,094 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 96,288 | 11,062 | 96,288 | 11,062 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,995 | 827,769 | 28,531.09 | 25,867.78 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,686 | 173,460 | 258,686 | 173,460 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,516 | 11,290 | 96,516 | 11,290 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 96,290 | 11,064 | 96,290 | 11,064 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,404,087 | 31,318,861 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,628,955 | 62,543,729 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,404,080 | 31,318,854 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,628,948 | 62,543,722 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,403,884 | 31,318,772 | 628.07 | 626.36 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,628,752 | 62,543,640 | 626.29 | 625.44 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 176,946 | 91,720 | 176,946 | 91,720 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,274 | 192,048 | 8,664.81 | 6,001.50 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,728,188 | 61,642,962 | 617.28 | 616.43 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,277 | 111,051 | 6,133.66 | 3,470.34 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,236 | 179,010 | 8,257.38 | 5,594.06 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,322 | 173,096 | 258,322 | 173,096 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 258,037 | 172,811 | 258,037 | 172,811 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,628,942 | 60,543,716 | 606.29 | 605.44 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,693 | 191,467 | 8,646.66 | 5,983.34 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 96,299 | 11,073 | 96,299 | 11,073 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 96,288 | 11,062 | 96,288 | 11,062 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 565,571,667 | 548,765,473 | 5,655.72 | 5,487.65 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 506,078 | 420,224 | 1,976.87 | 1,641.50 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 431,297 | 345,443 | 13,478.03 | 10,795.09 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 96,484 | 10,630 | 96,484 | 10,630 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 339,574 | 253,720 | 339,574 | 253,720 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 95,889 | 10,663 | 95,889 | 10,663 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 263,889 | 178,663 | 8,246.53 | 5,583.22 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,358 | 94,246 | 22,419.75 | 11,780.75 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,661 | 97,256 | 182,661 | 97,256 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 391,752 | 306,082 | 24.48 | 19.13 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 93,667 | 8,625 | 93,667 | 8,625 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 95,026 | 10,211 | 95,026 | 10,211 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 119,404 | 34,216 | 1,194.04 | 342.16 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 107,500 | 22,312 | 1,075 | 223.12 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 103,496 | 18,308 | 1,617.12 | 286.06 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 96,577 | 11,762 | 96,577 | 11,762 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 104,235 | 19,036 | 2,084.70 | 380.72 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 95,397 | 10,582 | 95,397 | 10,582 |
| blob | retained | 100 | finish | 1 / call | 1 | 175,091 | 90,049 | 175,091 | 90,049 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 93,631 | 8,589 | 93,631 | 8,589 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 95,301 | 10,486 | 95,301 | 10,486 |
| blob | retained | 100 | len | 1 / call | 1 | 95,309 | 10,494 | 95,309 | 10,494 |
| blob | retained | 100 | populate | 100 / byte | 1 | 381,419 | 295,904 | 3,814.19 | 2,959.04 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 103,007 | 17,819 | 6,437.94 | 1,113.69 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 95,706 | 10,891 | 95,706 | 10,891 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 103,447 | 18,259 | 1,616.36 | 285.30 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 103,903 | 18,715 | 1,039.03 | 187.15 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 103,385 | 18,197 | 2,067.70 | 363.94 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 96,375 | 11,560 | 96,375 | 11,560 |
| blob | retained | 100 | stats | 1 / call | 1 | 95,234 | 10,419 | 95,234 | 10,419 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 343,140 | 257,487 | 343,140 | 257,487 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 391,735 | 306,082 | 24.48 | 19.13 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 94,163 | 8,867 | 94,163 | 8,867 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 95,522 | 10,453 | 95,522 | 10,453 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,347 | 213,159 | 29.83 | 21.32 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,651 | 210,463 | 29.57 | 21.05 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 103,485 | 18,297 | 1,616.95 | 285.89 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 96,577 | 11,762 | 96,577 | 11,762 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 104,974 | 19,786 | 820.11 | 154.58 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 95,397 | 10,582 | 95,397 | 10,582 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 175,587 | 90,291 | 175,587 | 90,291 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 93,631 | 8,589 | 93,631 | 8,589 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 95,301 | 10,486 | 95,301 | 10,486 |
| blob | retained | 10,000 | len | 1 / call | 1 | 95,309 | 10,494 | 95,309 | 10,494 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 391,453 | 305,673 | 39.15 | 30.57 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 182,996 | 97,808 | 11,437.25 | 6,113 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 95,706 | 10,891 | 95,706 | 10,891 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 103,436 | 18,248 | 1,616.19 | 285.12 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 297,514 | 212,208 | 29.75 | 21.22 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 104,172 | 18,984 | 813.84 | 148.31 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 96,366 | 11,551 | 96,366 | 11,551 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 95,234 | 10,419 | 95,234 | 10,419 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,176 | 257,507 | 343,176 | 257,507 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 391,771 | 306,102 | 24.49 | 19.13 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 94,163 | 8,867 | 94,163 | 8,867 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 95,522 | 10,453 | 95,522 | 10,453 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,333,629 | 1,248,186 | 13.34 | 12.48 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,465,113 | 1,379,670 | 14.65 | 13.80 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 103,974 | 18,531 | 1,624.59 | 289.55 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,069 | 12,000 | 97,069 | 12,000 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,252 | 99,809 | 1,447.28 | 779.76 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 95,884 | 10,815 | 95,884 | 10,815 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,587 | 90,291 | 175,587 | 90,291 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 94,127 | 8,831 | 94,127 | 8,831 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 95,775 | 10,706 | 95,775 | 10,706 |
| blob | retained | 100,000 | len | 1 / call | 1 | 95,783 | 10,714 | 95,783 | 10,714 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,192,196 | 2,591,774 | 31.92 | 25.92 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,609 | 105,166 | 1,489.13 | 821.61 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 96,194 | 11,125 | 96,194 | 11,125 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 103,925 | 18,482 | 1,623.83 | 288.78 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,781,632 | 1,696,189 | 17.82 | 16.96 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 184,675 | 99,232 | 1,442.77 | 775.25 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 96,875 | 11,806 | 96,875 | 11,806 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 95,708 | 10,639 | 95,708 | 10,639 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,011 | 257,384 | 343,011 | 257,384 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,249 | 465,243 | 34.45 | 29.08 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 94,598 | 9,334 | 94,598 | 9,334 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 95,775 | 10,738 | 95,775 | 10,738 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 199,881 | 114,357 | 1,998.81 | 1,143.57 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 187,977 | 102,453 | 1,879.77 | 1,024.53 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 183,973 | 98,449 | 2,874.58 | 1,538.27 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 97,615 | 12,464 | 97,615 | 12,464 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 184,712 | 99,177 | 3,694.24 | 1,983.54 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 96,435 | 11,284 | 96,435 | 11,284 |
| blob | stable | 100 | finish | 1 / call | 1 | 176,022 | 90,758 | 176,022 | 90,758 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 94,787 | 9,409 | 94,787 | 9,409 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 96,339 | 11,188 | 96,339 | 11,188 |
| blob | stable | 100 | len | 1 / call | 1 | 96,347 | 11,196 | 96,347 | 11,196 |
| blob | stable | 100 | populate | 100 / byte | 1 | 375,131 | 289,280 | 3,751.31 | 2,892.80 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,253 | 97,735 | 11,453.31 | 6,108.44 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 96,744 | 11,593 | 96,744 | 11,593 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 183,924 | 98,400 | 2,873.81 | 1,537.50 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 184,374 | 98,742 | 1,843.74 | 987.42 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 183,631 | 98,113 | 3,672.62 | 1,962.26 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 97,413 | 12,262 | 97,413 | 12,262 |
| blob | stable | 100 | stats | 1 / call | 1 | 96,272 | 11,121 | 96,272 | 11,121 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 343,715 | 257,726 | 343,715 | 257,726 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 551,232 | 465,243 | 34.45 | 29.08 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 95,319 | 9,687 | 95,319 | 9,687 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 96,496 | 11,091 | 96,496 | 11,091 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 298,824 | 213,300 | 29.88 | 21.33 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 295,654 | 210,130 | 29.57 | 21.01 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 183,962 | 98,438 | 2,874.41 | 1,538.09 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 97,615 | 12,464 | 97,615 | 12,464 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,451 | 99,927 | 1,448.84 | 780.68 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 96,435 | 11,284 | 96,435 | 11,284 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 176,743 | 91,111 | 176,743 | 91,111 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 94,787 | 9,409 | 94,787 | 9,409 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 96,339 | 11,188 | 96,339 | 11,188 |
| blob | stable | 10,000 | len | 1 / call | 1 | 96,347 | 11,196 | 96,347 | 11,196 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 385,165 | 299,049 | 38.52 | 29.90 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,242 | 97,724 | 11,452.62 | 6,107.75 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 96,744 | 11,593 | 96,744 | 11,593 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 183,913 | 98,389 | 2,873.64 | 1,537.33 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 297,991 | 212,349 | 29.80 | 21.23 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 184,418 | 98,900 | 1,440.77 | 772.66 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 97,404 | 12,253 | 97,404 | 12,253 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 96,272 | 11,121 | 96,272 | 11,121 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,751 | 337,746 | 423,751 | 337,746 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,420 | 628,415 | 44.65 | 39.28 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 95,319 | 9,687 | 95,319 | 9,687 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 96,496 | 11,091 | 96,496 | 11,091 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,411,708 | 1,325,942 | 14.12 | 13.26 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,537,504 | 1,451,738 | 15.38 | 14.52 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 184,447 | 98,681 | 2,881.98 | 1,541.89 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,878 | 12,578 | 97,878 | 12,578 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 265,504 | 179,830 | 2,074.25 | 1,404.92 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 96,693 | 11,393 | 96,693 | 11,393 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 176,743 | 91,111 | 176,743 | 91,111 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 95,283 | 9,651 | 95,283 | 9,651 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 96,708 | 11,417 | 96,708 | 11,417 |
| blob | stable | 100,000 | len | 1 / call | 1 | 96,716 | 11,425 | 96,716 | 11,425 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,971,138 | 3,368,273 | 39.71 | 33.68 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,715 | 104,936 | 1,489.96 | 819.81 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 97,222 | 11,836 | 97,222 | 11,836 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 184,392 | 98,632 | 2,881.12 | 1,541.12 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,859,711 | 1,773,945 | 18.60 | 17.74 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 265,180 | 179,401 | 2,071.72 | 1,401.57 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 97,684 | 12,384 | 97,684 | 12,384 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 96,641 | 11,350 | 96,641 | 11,350 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 95,223 | 10,333 | 95,223 | 10,333 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 175,699 | 90,309 | 175,699 | 90,309 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 183,880 | 98,637 | 5,746.25 | 3,082.41 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 99,278 | 14,004 | 99,278 | 14,004 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 171,340 | 86,097 | 5,354.38 | 2,690.53 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,544,472 | 9,458,955 | 2,330.19 | 2,309.32 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 98,894 | 13,620 | 98,894 | 13,620 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 174,877 | 89,248 | 5,464.91 | 2,789 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 316,413 | 230,784 | 9,887.91 | 7,212 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 180,444 | 94,681 | 180,444 | 94,681 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 98,520 | 12,746 | 98,520 | 12,746 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 180,443 | 94,669 | 180,443 | 94,669 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 95,218 | 10,328 | 95,218 | 10,328 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 257,452 | 170,177 | 257,452 | 170,177 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 655,497 | 569,754 | 6,554.97 | 5,697.54 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 257,549 | 170,274 | 257,549 | 170,274 |
| bloom-filter | retained | 10,000 | capacity | 1 / calls | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| bloom-filter | retained | 10,000 | clear | 1 / calls | 1 | 175,699 | 90,309 | 175,699 | 90,309 |
| bloom-filter | retained | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 184,037 | 98,908 | 5,751.16 | 3,090.88 |
| bloom-filter | retained | 10,000 | contains_hit_single | 1 / queries | 1 | 99,278 | 14,004 | 99,278 | 14,004 |
| bloom-filter | retained | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 171,623 | 86,494 | 5,363.22 | 2,702.94 |
| bloom-filter | retained | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,628,834 | 9,543,317 | 2,350.79 | 2,329.91 |
| bloom-filter | retained | 10,000 | contains_miss_single | 1 / absent queries | 1 | 98,831 | 13,557 | 98,831 | 13,557 |
| bloom-filter | retained | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 175,081 | 89,307 | 5,471.28 | 2,790.84 |
| bloom-filter | retained | 10,000 | extend_new32 | 32 / insertions | 1 | 316,617 | 230,843 | 9,894.28 | 7,213.84 |
| bloom-filter | retained | 10,000 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 10,000 | insert_after_clear | 1 / insertions | 1 | 180,453 | 94,690 | 180,453 | 94,690 |
| bloom-filter | retained | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 98,520 | 12,746 | 98,520 | 12,746 |
| bloom-filter | retained | 10,000 | insert_new_single | 1 / insertions | 1 | 180,443 | 94,669 | 180,443 | 94,669 |
| bloom-filter | retained | 10,000 | is_empty_cleared | 1 / calls | 1 | 95,329 | 10,439 | 95,329 | 10,439 |
| bloom-filter | retained | 10,000 | is_empty_populated | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 10,000 | new_empty | 1 / calls | 1 | 417,452 | 330,177 | 417,452 | 330,177 |
| bloom-filter | retained | 10,000 | populate | 10,000 / insertion | 20 | 51,278,930 | 49,564,004 | 5,127.89 | 4,956.40 |
| bloom-filter | retained | 10,000 | with_config | 1 / calls | 1 | 417,549 | 330,274 | 417,549 | 330,274 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 175,699 | 90,309 | 175,699 | 90,309 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 434,053 | 348,924 | 13,564.16 | 10,903.88 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 179,591 | 94,317 | 179,591 | 94,317 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 421,324 | 336,195 | 13,166.38 | 10,506.09 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 11,081,154 | 10,995,637 | 2,705.36 | 2,684.48 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,144 | 93,870 | 179,144 | 93,870 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 425,033 | 339,259 | 13,282.28 | 10,601.84 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 806,569 | 720,795 | 25,205.28 | 22,524.84 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 340,764 | 255,001 | 340,764 | 255,001 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 178,831 | 93,057 | 178,831 | 93,057 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 340,754 | 254,980 | 340,754 | 254,980 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 95,329 | 10,439 | 95,329 | 10,439 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 249,828 | 162,553 | 249,828 | 162,553 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 605,004,981 | 588,198,422 | 6,050.05 | 5,881.98 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 249,925 | 162,650 | 249,925 | 162,650 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 96,277 | 11,051 | 96,277 | 11,051 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 176,935 | 91,209 | 176,935 | 91,209 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 260,209 | 174,630 | 8,131.53 | 5,457.19 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 179,999 | 94,389 | 179,999 | 94,389 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 247,669 | 162,090 | 7,739.66 | 5,065.31 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,925,436 | 8,839,583 | 2,179.06 | 2,158.10 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 179,615 | 94,005 | 179,615 | 94,005 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 250,518 | 164,553 | 7,828.69 | 5,142.28 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 469,078 | 383,113 | 14,658.69 | 11,972.28 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 96,325 | 11,099 | 96,325 | 11,099 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,254 | 255,155 | 341,254 | 255,155 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,423 | 93,313 | 179,423 | 93,313 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,253 | 255,143 | 341,253 | 255,143 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 96,392 | 11,166 | 96,392 | 11,166 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 96,272 | 11,046 | 96,272 | 11,046 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 408,013 | 320,402 | 408,013 | 320,402 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 789,636 | 703,557 | 7,896.36 | 7,035.57 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 408,110 | 320,499 | 408,110 | 320,499 |
| bloom-filter | stable | 10,000 | capacity | 1 / calls | 1 | 96,397 | 11,171 | 96,397 | 11,171 |
| bloom-filter | stable | 10,000 | clear | 1 / calls | 1 | 176,935 | 91,209 | 176,935 | 91,209 |
| bloom-filter | stable | 10,000 | contains_hit_batch32 | 32 / queries | 1 | 259,945 | 174,480 | 8,123.28 | 5,452.50 |
| bloom-filter | stable | 10,000 | contains_hit_single | 1 / queries | 1 | 179,999 | 94,389 | 179,999 | 94,389 |
| bloom-filter | stable | 10,000 | contains_miss_batch32 | 32 / absent queries | 1 | 247,531 | 162,066 | 7,735.34 | 5,064.56 |
| bloom-filter | stable | 10,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,928,976 | 8,843,123 | 2,179.93 | 2,158.97 |
| bloom-filter | stable | 10,000 | contains_miss_single | 1 / absent queries | 1 | 179,552 | 93,942 | 179,552 | 93,942 |
| bloom-filter | stable | 10,000 | extend_duplicates32 | 32 / insertions | 1 | 250,569 | 164,573 | 7,830.28 | 5,142.91 |
| bloom-filter | stable | 10,000 | extend_new32 | 32 / insertions | 1 | 469,129 | 383,133 | 14,660.28 | 11,972.91 |
| bloom-filter | stable | 10,000 | info | 1 / calls | 1 | 96,325 | 11,099 | 96,325 | 11,099 |
| bloom-filter | stable | 10,000 | insert_after_clear | 1 / insertions | 1 | 341,034 | 255,040 | 341,034 | 255,040 |
| bloom-filter | stable | 10,000 | insert_duplicate_single | 1 / insertions | 1 | 179,423 | 93,313 | 179,423 | 93,313 |
| bloom-filter | stable | 10,000 | insert_new_single | 1 / insertions | 1 | 341,253 | 255,143 | 341,253 | 255,143 |
| bloom-filter | stable | 10,000 | is_empty_cleared | 1 / calls | 1 | 96,154 | 11,033 | 96,154 | 11,033 |
| bloom-filter | stable | 10,000 | is_empty_populated | 1 / calls | 1 | 96,392 | 11,166 | 96,392 | 11,166 |
| bloom-filter | stable | 10,000 | new_empty | 1 / calls | 1 | 408,017 | 320,406 | 408,017 | 320,406 |
| bloom-filter | stable | 10,000 | populate | 10,000 / insertion | 20 | 48,635,131 | 46,913,134 | 4,863.51 | 4,691.31 |
| bloom-filter | stable | 10,000 | with_config | 1 / calls | 1 | 408,114 | 320,503 | 408,114 | 320,503 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 96,397 | 11,171 | 96,397 | 11,171 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 176,935 | 91,209 | 176,935 | 91,209 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 427,145 | 341,680 | 13,348.28 | 10,677.50 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 180,224 | 94,614 | 180,224 | 94,614 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 494,416 | 408,951 | 15,450.50 | 12,779.72 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,100,848 | 10,014,995 | 2,466.03 | 2,445.07 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,777 | 94,167 | 179,777 | 94,167 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 417,705 | 331,709 | 13,053.28 | 10,365.91 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,265 | 870,269 | 29,883.28 | 27,195.91 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 96,325 | 11,099 | 96,325 | 11,099 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,257 | 335,263 | 421,257 | 335,263 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,646 | 93,536 | 179,646 | 93,536 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,476 | 335,366 | 421,476 | 335,366 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 96,154 | 11,033 | 96,154 | 11,033 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 96,392 | 11,166 | 96,392 | 11,166 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 408,017 | 320,406 | 408,017 | 320,406 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 601,110,867 | 584,234,592 | 6,011.11 | 5,842.35 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 408,114 | 320,503 | 408,114 | 320,503 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 184,468 | 98,655 | 1,844.68 | 986.55 |
| cell | retained | 100 | get | 100 / byte | 1 | 99,938 | 14,678 | 999.38 | 146.78 |
| cell | retained | 100 | populate | 1 / set | 1 | 186,440 | 100,919 | 186,440 | 100,919 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 201,672 | 115,869 | 201,672 | 115,869 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 184,795 | 98,992 | 184,795 | 98,992 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 181,731 | 96,281 | 181,731 | 96,281 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 197,992 | 112,189 | 197,992 | 112,189 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 180,990 | 95,200 | 180,990 | 95,200 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 181,620 | 95,807 | 181,620 | 95,807 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 474,780 | 388,967 | 47.48 | 38.90 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 278,572 | 193,312 | 27.86 | 19.33 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 373,486 | 287,965 | 373,486 | 287,965 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 473,978 | 387,900 | 473,978 | 387,900 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 473,054 | 386,976 | 473,054 | 386,976 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 181,731 | 96,281 | 181,731 | 96,281 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 371,305 | 285,227 | 371,305 | 285,227 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 370,381 | 284,303 | 370,381 | 284,303 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 196,113 | 110,035 | 196,113 | 110,035 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,307,280 | 2,221,467 | 23.07 | 22.21 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,418,572 | 1,333,312 | 14.19 | 13.33 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,222,716 | 1,137,195 | 1,222,716 | 1,137,195 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,603,978 | 2,517,900 | 2,603,978 | 2,517,900 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,603,054 | 2,516,976 | 2,603,054 | 2,516,976 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 341,731 | 256,281 | 341,731 | 256,281 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,281,305 | 1,195,227 | 1,281,305 | 1,195,227 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,280,381 | 1,194,303 | 1,280,381 | 1,194,303 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 971,113 | 885,035 | 971,113 | 885,035 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 346,349 | 260,200 | 3,463.49 | 2,602 |
| cell | stable | 100 | get | 100 / byte | 1 | 181,699 | 96,103 | 1,816.99 | 961.03 |
| cell | stable | 100 | populate | 1 / set | 1 | 348,156 | 262,299 | 348,156 | 262,299 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 364,580 | 278,441 | 364,580 | 278,441 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 347,330 | 261,191 | 347,330 | 261,191 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 344,580 | 258,794 | 344,580 | 258,794 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 359,235 | 273,096 | 359,235 | 273,096 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 341,628 | 255,502 | 341,628 | 255,502 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 342,479 | 256,343 | 342,479 | 256,343 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 656,948 | 570,785 | 65.69 | 57.08 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 380,648 | 295,038 | 38.06 | 29.50 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 533,128 | 447,271 | 533,128 | 447,271 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 815,634 | 729,366 | 815,634 | 729,366 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 814,710 | 728,442 | 814,710 | 728,442 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 342,280 | 256,494 | 342,280 | 256,494 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 531,943 | 445,643 | 531,943 | 445,643 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 531,019 | 444,719 | 531,019 | 444,719 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 356,751 | 270,451 | 356,751 | 270,451 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,909,448 | 2,823,285 | 29.09 | 28.23 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,020,648 | 1,935,038 | 20.21 | 19.35 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,380,366 | 1,294,509 | 1,380,366 | 1,294,509 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,045,634 | 2,959,366 | 3,045,634 | 2,959,366 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,044,710 | 2,958,442 | 3,044,710 | 2,958,442 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 502,280 | 416,494 | 502,280 | 416,494 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,361,943 | 1,275,643 | 1,361,943 | 1,275,643 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,361,019 | 1,274,719 | 1,361,019 | 1,274,719 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 1,051,751 | 965,451 | 1,051,751 | 965,451 |
| deque | retained | 100 | back | 1 / entry | 1 | 96,624 | 11,734 | 96,624 | 11,734 |
| deque | retained | 100 | front | 1 / entry | 1 | 96,598 | 11,708 | 96,598 | 11,708 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,840 | 85,950 | 5,338.75 | 2,685.94 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 97,244 | 12,354 | 97,244 | 12,354 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 95,532 | 10,642 | 95,532 | 10,642 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 95,198 | 10,308 | 95,198 | 10,308 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 123,289 | 38,399 | 2,417.43 | 752.92 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 148,267 | 63,377 | 1,482.67 | 633.77 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,282 | 38,392 | 2,417.29 | 752.78 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 148,260 | 63,370 | 1,482.60 | 633.70 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,311 | 38,421 | 2,417.86 | 753.35 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,289 | 63,399 | 1,482.89 | 633.99 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 96,156 | 11,266 | 96,156 | 11,266 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,848 | 27,958 | 3,526.50 | 873.69 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 146,632 | 61,742 | 1,466.32 | 617.42 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,341 | 27,451 | 3,510.66 | 857.84 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,290 | 17,400 | 3,196.56 | 543.75 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 97,049 | 12,159 | 97,049 | 12,159 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 96,764 | 11,874 | 96,764 | 11,874 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 146,254 | 61,364 | 1,462.54 | 613.64 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,249 | 27,359 | 3,507.78 | 854.97 |
| deque | retained | 100 | len | 1 / call | 1 | 95,205 | 10,315 | 95,205 | 10,315 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,318 | 228,847 | 9,822.44 | 7,151.47 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,476 | 93,005 | 178,476 | 93,005 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,412 | 237,941 | 10,106.62 | 7,435.66 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 178,897 | 93,426 | 178,897 | 93,426 |
| deque | retained | 100 | populate | 100 / entry | 1 | 639,916 | 554,700 | 6,399.16 | 5,547 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,384 | 231,913 | 9,918.25 | 7,247.28 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 178,156 | 92,685 | 178,156 | 92,685 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,770 | 246,299 | 10,367.81 | 7,696.84 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,617 | 93,146 | 178,617 | 93,146 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 96,536 | 11,646 | 96,536 | 11,646 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,483 | 17,593 | 3,202.59 | 549.78 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,046 | 14,156 | 12,380.75 | 1,769.50 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 216,480 | 131,009 | 2,164.80 | 1,310.09 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,427 | 102,956 | 5,888.34 | 3,217.38 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,453 | 92,982 | 178,453 | 92,982 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 176,744 | 91,854 | 176,744 | 91,854 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 96,718 | 11,828 | 96,718 | 11,828 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 346,956 | 262,066 | 10,842.38 | 8,189.56 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,606 | 92,716 | 177,606 | 92,716 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,532 | 10,642 | 95,532 | 10,642 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 95,318 | 10,428 | 95,318 | 10,428 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,747,611 | 2,662,721 | 549.41 | 532.44 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,397,329 | 5,312,439 | 539.73 | 531.24 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,747,604 | 2,662,714 | 549.41 | 532.44 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,397,322 | 5,312,432 | 539.73 | 531.24 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,747,633 | 2,662,743 | 549.42 | 532.44 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,397,351 | 5,312,461 | 539.74 | 531.25 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,156 | 11,266 | 96,156 | 11,266 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,210 | 108,320 | 6,037.81 | 3,385 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,306,594 | 5,221,704 | 530.66 | 522.17 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,341 | 27,451 | 3,510.66 | 857.84 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,565 | 97,675 | 5,705.16 | 3,052.34 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,411 | 92,521 | 177,411 | 92,521 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 177,126 | 92,236 | 177,126 | 92,236 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,197,316 | 5,112,426 | 519.73 | 511.24 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,611 | 107,721 | 6,019.09 | 3,366.28 |
| deque | retained | 10,000 | len | 1 / call | 1 | 95,325 | 10,435 | 95,325 | 10,435 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 476,161 | 390,690 | 14,880.03 | 12,209.06 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 258,596 | 173,125 | 258,596 | 173,125 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 326,604 | 241,133 | 10,206.38 | 7,535.41 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 178,897 | 93,426 | 178,897 | 93,426 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 51,172,315 | 49,465,665 | 5,117.23 | 4,946.57 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 477,790 | 392,319 | 14,930.94 | 12,259.97 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 348,148 | 262,677 | 348,148 | 262,677 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 492,176 | 406,705 | 15,380.50 | 12,709.53 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 178,617 | 93,146 | 178,617 | 93,146 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 96,536 | 11,646 | 96,536 | 11,646 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,758 | 97,868 | 5,711.19 | 3,058.38 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,046 | 94,156 | 22,380.75 | 11,769.50 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 271,411 | 185,940 | 1,060.20 | 726.33 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 191,408 | 105,937 | 5,981.50 | 3,310.53 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 178,453 | 92,982 | 178,453 | 92,982 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 176,744 | 91,854 | 176,744 | 91,854 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 96,718 | 11,828 | 96,718 | 11,828 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,816 | 1,312,926 | 43,681.75 | 41,028.94 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,968 | 173,078 | 257,968 | 173,078 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,532 | 10,642 | 95,532 | 10,642 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 95,318 | 10,428 | 95,318 | 10,428 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,360,737 | 26,275,847 | 527.20 | 525.51 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,703,163 | 52,618,273 | 527.03 | 526.18 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,360,730 | 26,275,840 | 527.20 | 525.51 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,703,156 | 52,618,266 | 527.03 | 526.18 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,360,759 | 26,275,869 | 527.20 | 525.51 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,703,185 | 52,618,295 | 527.03 | 526.18 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,156 | 11,266 | 96,156 | 11,266 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,572 | 188,682 | 8,549.12 | 5,896.31 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,802,428 | 51,717,538 | 518.02 | 517.18 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,341 | 27,451 | 3,510.66 | 857.84 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,486 | 177,596 | 8,202.69 | 5,549.88 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,773 | 172,883 | 257,773 | 172,883 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,488 | 172,598 | 257,488 | 172,598 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,703,150 | 50,618,260 | 507.03 | 506.18 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,973 | 188,083 | 8,530.41 | 5,877.59 |
| deque | retained | 100,000 | len | 1 / call | 1 | 95,325 | 10,435 | 95,325 | 10,435 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,583 | 551,112 | 19,893.22 | 17,222.25 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,596 | 173,125 | 258,596 | 173,125 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 407,026 | 321,555 | 12,719.56 | 10,048.59 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 178,897 | 93,426 | 178,897 | 93,426 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,897,652 | 525,171,514 | 5,418.98 | 5,251.72 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 638,190 | 552,719 | 19,943.44 | 17,272.47 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 338,156 | 252,685 | 338,156 | 252,685 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,576 | 487,105 | 17,893 | 15,222.03 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,617 | 93,146 | 178,617 | 93,146 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 96,536 | 11,646 | 96,536 | 11,646 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,679 | 177,789 | 8,208.72 | 5,555.91 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,046 | 94,156 | 22,380.75 | 11,769.50 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 354,787 | 269,316 | 1,385.89 | 1,052.02 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,830 | 186,359 | 8,494.69 | 5,823.72 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,453 | 92,982 | 178,453 | 92,982 |
| deque | stable | 100 | back | 1 / entry | 1 | 177,472 | 92,360 | 177,472 | 92,360 |
| deque | stable | 100 | front | 1 / entry | 1 | 177,446 | 92,334 | 177,446 | 92,334 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,368 | 166,142 | 7,855.25 | 5,191.94 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 177,893 | 92,781 | 177,893 | 92,781 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 96,254 | 11,142 | 96,254 | 11,142 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 96,031 | 10,919 | 96,031 | 10,919 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 209,000 | 123,888 | 4,098.04 | 2,429.18 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 238,937 | 153,825 | 2,389.37 | 1,538.25 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,993 | 123,881 | 4,097.90 | 2,429.04 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,930 | 153,818 | 2,389.30 | 1,538.18 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 209,018 | 123,897 | 4,098.39 | 2,429.35 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,955 | 153,834 | 2,389.55 | 1,538.34 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 177,015 | 91,789 | 177,015 | 91,789 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,827 | 111,601 | 6,150.84 | 3,487.53 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 237,527 | 152,301 | 2,375.27 | 1,523.01 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,408 | 111,182 | 6,137.75 | 3,474.44 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,806 | 99,586 | 5,775.19 | 3,112.06 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 177,595 | 92,483 | 177,595 | 92,483 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 177,535 | 92,309 | 177,535 | 92,309 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,924 | 151,812 | 2,369.24 | 1,518.12 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,228 | 111,002 | 6,132.12 | 3,468.81 |
| deque | stable | 100 | len | 1 / call | 1 | 96,038 | 10,926 | 96,038 | 10,926 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,898 | 389,091 | 14,840.56 | 12,159.09 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,506 | 173,813 | 259,506 | 173,813 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,856 | 395,049 | 15,026.75 | 12,345.28 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 339,723 | 254,030 | 339,723 | 254,030 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,134 | 689,582 | 7,751.34 | 6,895.82 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,639 | 385,832 | 14,738.72 | 12,057.25 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 338,879 | 253,186 | 338,879 | 253,186 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,142 | 397,335 | 15,098.19 | 12,416.72 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,247 | 253,554 | 339,247 | 253,554 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 177,395 | 92,169 | 177,395 | 92,169 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,999 | 99,779 | 5,781.22 | 3,118.09 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,835 | 94,622 | 22,479.38 | 11,827.75 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 373,732 | 288,039 | 3,737.32 | 2,880.39 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,214 | 262,521 | 10,881.69 | 8,203.78 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,176 | 253,483 | 339,176 | 253,483 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 177,706 | 92,480 | 177,706 | 92,480 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 177,680 | 92,454 | 177,680 | 92,454 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 343,825 | 258,599 | 10,744.53 | 8,081.22 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,392 | 93,166 | 178,392 | 93,166 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,479 | 11,253 | 96,479 | 11,253 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 96,265 | 11,039 | 96,265 | 11,039 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,329,845 | 3,244,619 | 665.84 | 648.79 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,400,732 | 6,315,506 | 640.07 | 631.55 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,329,838 | 3,244,612 | 665.83 | 648.79 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,400,725 | 6,315,499 | 640.07 | 631.55 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,329,642 | 3,244,530 | 665.80 | 648.78 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,400,529 | 6,315,417 | 640.05 | 631.54 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 177,015 | 91,789 | 177,015 | 91,789 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 277,101 | 191,875 | 8,659.41 | 5,996.09 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,309,997 | 6,224,771 | 631.00 | 622.48 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,408 | 111,182 | 6,137.75 | 3,474.44 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,486 | 179,260 | 8,265.19 | 5,601.88 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 178,094 | 92,868 | 178,094 | 92,868 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,809 | 92,583 | 177,809 | 92,583 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,200,719 | 6,115,493 | 620.07 | 611.55 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,502 | 191,276 | 8,640.69 | 5,977.38 |
| deque | stable | 10,000 | len | 1 / call | 1 | 96,272 | 11,046 | 96,272 | 11,046 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 637,291 | 551,484 | 19,915.34 | 17,233.88 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 259,740 | 173,933 | 259,740 | 173,933 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 484,523 | 398,716 | 15,141.34 | 12,459.88 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 339,948 | 254,141 | 339,948 | 254,141 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 51,279,157 | 49,565,447 | 5,127.92 | 4,956.54 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 631,929 | 546,122 | 19,747.78 | 17,066.31 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 507,673 | 421,980 | 507,673 | 421,980 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 643,432 | 557,625 | 20,107.25 | 17,425.78 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 339,247 | 253,554 | 339,247 | 253,554 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 177,395 | 92,169 | 177,395 | 92,169 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,679 | 179,453 | 8,271.22 | 5,607.91 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,950 | 94,838 | 22,493.75 | 11,854.75 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 424,273 | 338,466 | 1,657.32 | 1,322.13 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 350,920 | 265,113 | 10,966.25 | 8,284.78 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 339,401 | 253,594 | 339,401 | 253,594 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 177,706 | 92,480 | 177,706 | 92,480 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 177,680 | 92,454 | 177,680 | 92,454 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,045 | 826,819 | 28,501.41 | 25,838.09 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,666 | 173,440 | 258,666 | 173,440 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,479 | 11,253 | 96,479 | 11,253 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 96,265 | 11,039 | 96,265 | 11,039 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,454,155 | 31,368,929 | 629.07 | 627.37 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,729,022 | 62,643,796 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,454,148 | 31,368,922 | 629.07 | 627.37 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,729,015 | 62,643,789 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,453,952 | 31,368,840 | 629.07 | 627.36 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,728,819 | 62,643,707 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 177,015 | 91,789 | 177,015 | 91,789 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,375 | 192,149 | 8,667.97 | 6,004.66 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,828,287 | 61,743,061 | 618.28 | 617.43 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,408 | 111,182 | 6,137.75 | 3,474.44 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,288 | 179,062 | 8,259 | 5,595.69 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,368 | 173,142 | 258,368 | 173,142 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 258,083 | 172,857 | 258,083 | 172,857 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,729,009 | 60,643,783 | 607.29 | 606.44 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,776 | 191,550 | 8,649.25 | 5,985.94 |
| deque | stable | 100,000 | len | 1 / call | 1 | 96,272 | 11,046 | 96,272 | 11,046 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 717,625 | 631,818 | 22,425.78 | 19,744.31 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,740 | 173,933 | 259,740 | 173,933 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 564,857 | 479,050 | 17,651.78 | 14,970.31 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 339,948 | 254,141 | 339,948 | 254,141 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 551,003,208 | 534,207,354 | 5,510.03 | 5,342.07 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,241 | 546,434 | 19,757.53 | 17,076.06 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 418,879 | 333,186 | 418,879 | 333,186 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,744 | 557,937 | 20,117 | 17,435.53 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,247 | 253,554 | 339,247 | 253,554 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 177,395 | 92,169 | 177,395 | 92,169 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,481 | 179,255 | 8,265.03 | 5,601.72 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,950 | 94,838 | 22,493.75 | 11,854.75 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 506,945 | 421,138 | 1,980.25 | 1,645.07 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,254 | 345,447 | 13,476.69 | 10,795.22 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,401 | 253,594 | 339,401 | 253,594 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 110,340 | 25,066 | 110,340 | 25,066 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 383,319 | 298,045 | 383,319 | 298,045 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 383,371 | 298,097 | 383,371 | 298,097 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 122,361 | 37,087 | 122,361 | 37,087 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 701,791 | 615,691 | 7,017.91 | 6,156.91 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 348,716 | 262,616 | 10,897.38 | 8,206.75 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,939 | 14,665 | 99,939 | 14,665 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 99,090 | 13,816 | 99,090 | 13,816 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 344,775 | 259,501 | 3,447.75 | 2,595.01 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 383,973 | 298,699 | 3,839.73 | 2,986.99 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,150 | 103,376 | 189,150 | 103,376 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,169 | 16,395 | 102,169 | 16,395 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 639,937 | 554,308 | 19,998.03 | 17,322.12 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 123,567 | 38,293 | 123,567 | 38,293 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 382,696 | 297,422 | 382,696 | 297,422 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 392,238 | 306,964 | 3,922.38 | 3,069.64 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 384,992 | 299,718 | 3,849.92 | 2,997.18 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 203,601 | 118,358 | 6,362.53 | 3,698.69 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 100,070 | 14,796 | 100,070 | 14,796 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 101,103 | 15,829 | 101,103 | 15,829 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 99,702 | 14,428 | 99,702 | 14,428 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 179,057 | 93,814 | 5,595.53 | 2,931.69 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 99,135 | 13,861 | 99,135 | 13,861 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 187,898 | 102,124 | 187,898 | 102,124 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 743,387 | 657,644 | 23,230.84 | 20,551.38 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,189 | 112,415 | 198,189 | 112,415 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,050 | 113,276 | 199,050 | 113,276 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,266 | 10,376 | 95,266 | 10,376 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 384,765 | 299,491 | 3,847.65 | 2,994.91 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 219,539 | 134,166 | 6,860.59 | 4,192.69 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 345,485 | 260,211 | 3,454.85 | 2,602.11 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 344,597 | 259,323 | 3,445.97 | 2,593.23 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,273 | 10,383 | 95,273 | 10,383 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,205 | 159,930 | 247,205 | 159,930 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,083,218 | 1,997,027 | 20,832.18 | 19,970.27 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,184 | 101,410 | 187,184 | 101,410 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 197,475 | 111,701 | 197,475 | 111,701 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,046 | 105,272 | 191,046 | 105,272 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,032 | 16,258 | 102,032 | 16,258 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 189,160 | 103,386 | 189,160 | 103,386 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,203 | 16,429 | 102,203 | 16,429 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,442 | 9,552 | 94,442 | 9,552 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,266 | 102,492 | 188,266 | 102,492 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 198,180 | 112,406 | 198,180 | 112,406 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,384 | 105,610 | 191,384 | 105,610 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 101,988 | 16,214 | 101,988 | 16,214 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 639,713 | 554,084 | 19,991.03 | 17,315.12 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 384,568 | 299,294 | 3,845.68 | 2,992.94 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 344,267 | 258,993 | 3,442.67 | 2,589.93 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 188,786 | 103,012 | 188,786 | 103,012 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 198,685 | 112,911 | 198,685 | 112,911 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 384,383 | 299,109 | 3,843.83 | 2,991.09 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 383,358 | 298,084 | 3,833.58 | 2,980.84 |
| hash-map | retained | 10,000 | all_false | 1 / calls | 1 | 525,413 | 440,139 | 525,413 | 440,139 |
| hash-map | retained | 10,000 | all_true | 1 / calls | 1 | 35,902,924 | 35,817,650 | 35,902,924 | 35,817,650 |
| hash-map | retained | 10,000 | any_false | 1 / calls | 1 | 35,912,876 | 35,827,602 | 35,912,876 | 35,827,602 |
| hash-map | retained | 10,000 | any_true | 1 / calls | 1 | 23,348,675 | 23,263,401 | 23,348,675 | 23,263,401 |
| hash-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 129,469,128 | 128,608,128 | 12,946.91 | 12,860.81 |
| hash-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,311,760 | 3,225,660 | 103,492.50 | 100,801.88 |
| hash-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 340,729 | 255,455 | 340,729 | 255,455 |
| hash-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 260,090 | 174,816 | 260,090 | 174,816 |
| hash-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 32,231,581 | 32,146,307 | 3,223.16 | 3,214.63 |
| hash-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 36,151,579 | 36,066,305 | 3,615.16 | 3,606.63 |
| hash-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 511,765 | 425,991 | 511,765 | 425,991 |
| hash-map | retained | 10,000 | edit_miss_single | 1 / calls | 1 | 265,901 | 180,127 | 265,901 | 180,127 |
| hash-map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,195,009 | 4,108,877 | 131,094.03 | 128,402.41 |
| hash-map | retained | 10,000 | find_hit | 1 / calls | 1 | 23,343,697 | 23,258,423 | 23,343,697 | 23,258,423 |
| hash-map | retained | 10,000 | find_miss | 1 / calls | 1 | 35,902,181 | 35,816,907 | 35,902,181 | 35,816,907 |
| hash-map | retained | 10,000 | fold_full | 10,000 / entries | 1 | 36,862,123 | 36,776,849 | 3,686.21 | 3,677.68 |
| hash-map | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 36,132,177 | 36,046,903 | 3,613.22 | 3,604.69 |
| hash-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 2,632,986 | 2,547,857 | 82,280.81 | 79,620.53 |
| hash-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,860 | 255,586 | 340,860 | 255,586 |
| hash-map | retained | 10,000 | get_key_value_hit | 1 / calls | 1 | 341,795 | 256,521 | 341,795 | 256,521 |
| hash-map | retained | 10,000 | get_key_value_miss | 1 / calls | 1 | 260,715 | 175,441 | 260,715 | 175,441 |
| hash-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 1,884,731 | 1,799,602 | 58,897.84 | 56,237.56 |
| hash-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 260,135 | 174,861 | 260,135 | 174,861 |
| hash-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 510,513 | 424,739 | 510,513 | 424,739 |
| hash-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,616,497 | 4,530,511 | 144,265.53 | 141,578.47 |
| hash-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,696 | 515,922 | 601,696 | 515,922 |
| hash-map | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,983 | 516,209 | 601,983 | 516,209 |
| hash-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,386 | 10,496 | 95,386 | 10,496 |
| hash-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 36,191,350 | 36,106,076 | 3,619.14 | 3,610.61 |
| hash-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,684,105 | 1,598,976 | 52,628.28 | 49,968 |
| hash-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 32,231,670 | 32,146,396 | 3,223.17 | 3,214.64 |
| hash-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 32,181,903 | 32,096,629 | 3,218.19 | 3,209.66 |
| hash-map | retained | 10,000 | len | 1 / calls | 1 | 95,393 | 10,503 | 95,393 | 10,503 |
| hash-map | retained | 10,000 | new_empty | 1 / calls | 1 | 732,707 | 645,432 | 732,707 | 645,432 |
| hash-map | retained | 10,000 | populate | 10,000 / entry | 20 | 292,476,462 | 290,751,909 | 29,247.65 | 29,075.19 |
| hash-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 509,799 | 424,025 | 509,799 | 424,025 |
| hash-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 600,982 | 515,208 | 600,982 | 515,208 |
| hash-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 692,612 | 606,512 | 692,612 | 606,512 |
| hash-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,764 | 179,990 | 265,764 | 179,990 |
| hash-map | retained | 10,000 | replace_hit_single | 1 / calls | 1 | 511,775 | 426,001 | 511,775 | 426,001 |
| hash-map | retained | 10,000 | replace_miss_single | 1 / calls | 1 | 265,935 | 180,161 | 265,935 | 180,161 |
| hash-map | retained | 10,000 | storage | 1 / calls | 1 | 94,442 | 9,552 | 94,442 | 9,552 |
| hash-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 510,881 | 425,107 | 510,881 | 425,107 |
| hash-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 601,687 | 515,913 | 601,687 | 515,913 |
| hash-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 692,950 | 606,850 | 692,950 | 606,850 |
| hash-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 265,720 | 179,946 | 265,720 | 179,946 |
| hash-map | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,193,539 | 4,107,439 | 131,048.09 | 128,357.47 |
| hash-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 36,171,353 | 36,086,079 | 3,617.14 | 3,608.61 |
| hash-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 32,181,573 | 32,096,299 | 3,218.16 | 3,209.63 |
| hash-map | retained | 10,000 | upsert_existing_single | 1 / calls | 1 | 511,401 | 425,627 | 511,401 | 425,627 |
| hash-map | retained | 10,000 | upsert_new_single | 1 / calls | 1 | 602,192 | 516,418 | 602,192 | 516,418 |
| hash-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 36,151,368 | 36,066,094 | 3,615.14 | 3,606.61 |
| hash-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 36,091,564 | 36,006,290 | 3,609.16 | 3,600.63 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 440,475 | 355,201 | 440,475 | 355,201 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,877,966 | 392,792,692 | 392,877,966 | 392,792,692 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,977,918 | 392,892,644 | 392,977,918 | 392,892,644 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,246,765 | 125,161,491 | 125,246,765 | 125,161,491 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,793,139,127 | 6,784,701,327 | 67,931.39 | 67,847.01 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,404,569 | 5,318,469 | 168,892.78 | 166,202.16 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 421,229 | 335,955 | 421,229 | 335,955 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 340,506 | 255,232 | 340,506 | 255,232 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 356,176,918 | 356,091,644 | 3,561.77 | 3,560.92 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,376,916 | 395,291,642 | 3,953.77 | 3,952.92 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,324 | 508,550 | 594,324 | 508,550 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,567 | 261,793 | 347,567 | 261,793 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,493,971 | 8,407,839 | 265,436.59 | 262,744.97 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 125,222,816 | 125,137,542 | 125,222,816 | 125,137,542 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 392,877,223 | 392,791,949 | 392,877,223 | 392,791,949 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 402,477,165 | 402,391,891 | 4,024.77 | 4,023.92 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 395,177,219 | 395,091,945 | 3,951.77 | 3,950.92 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,648,608 | 6,563,479 | 207,769 | 205,108.72 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,360 | 336,086 | 421,360 | 336,086 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 422,295 | 337,021 | 422,295 | 337,021 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 341,131 | 255,857 | 341,131 | 255,857 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,137,593 | 4,052,464 | 129,299.78 | 126,639.50 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,551 | 255,277 | 340,551 | 255,277 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,072 | 507,298 | 593,072 | 507,298 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,559,371 | 7,473,385 | 236,230.34 | 233,543.28 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,849 | 598,075 | 683,849 | 598,075 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 833,025 | 746,793 | 833,025 | 746,793 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,386 | 10,496 | 95,386 | 10,496 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,776,392 | 395,691,118 | 3,957.76 | 3,956.91 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,732,269 | 2,646,875 | 85,383.41 | 82,714.84 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 356,176,712 | 356,091,438 | 3,561.77 | 3,560.91 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,677,240 | 355,591,966 | 3,556.77 | 3,555.92 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,393 | 10,503 | 95,393 | 10,503 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,070 | 479,795 | 567,070 | 479,795 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,323,823,710 | 6,306,920,991 | 63,238.24 | 63,069.21 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 592,358 | 506,584 | 592,358 | 506,584 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 683,135 | 597,361 | 683,135 | 597,361 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,885 | 591,111 | 676,885 | 591,111 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,430 | 261,656 | 347,430 | 261,656 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 594,334 | 508,560 | 594,334 | 508,560 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,601 | 261,827 | 347,601 | 261,827 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,442 | 9,552 | 94,442 | 9,552 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,440 | 507,666 | 593,440 | 507,666 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 683,840 | 598,066 | 683,840 | 598,066 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 677,223 | 591,449 | 677,223 | 591,449 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,386 | 261,612 | 347,386 | 261,612 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,496,564 | 8,410,464 | 265,517.62 | 262,827 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,576,395 | 395,491,121 | 3,955.76 | 3,954.91 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,676,910 | 355,591,636 | 3,556.77 | 3,555.92 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 593,960 | 508,186 | 593,960 | 508,186 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,347 | 598,573 | 684,347 | 598,573 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,376,410 | 395,291,136 | 3,953.76 | 3,952.91 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,776,901 | 394,691,627 | 3,947.77 | 3,946.92 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 194,351 | 108,741 | 194,351 | 108,741 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 507,937 | 422,327 | 507,937 | 422,327 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 507,989 | 422,379 | 507,989 | 422,379 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 208,185 | 122,575 | 208,185 | 122,575 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 845,480 | 759,044 | 8,454.80 | 7,590.44 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 505,652 | 419,216 | 15,801.62 | 13,100.50 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 183,497 | 98,001 | 183,497 | 98,001 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 182,513 | 97,017 | 182,513 | 97,017 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 459,064 | 373,454 | 4,590.64 | 3,734.54 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 508,562 | 422,952 | 5,085.62 | 4,229.52 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,092 | 266,982 | 353,092 | 266,982 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,966 | 99,856 | 185,966 | 99,856 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 824,830 | 738,865 | 25,775.94 | 23,089.53 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 209,391 | 123,781 | 209,391 | 123,781 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 507,314 | 421,704 | 507,314 | 421,704 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 516,856 | 431,246 | 5,168.56 | 4,312.46 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 509,610 | 424,000 | 5,096.10 | 4,240 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 320,197 | 234,618 | 10,006.16 | 7,331.81 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 183,865 | 98,255 | 183,865 | 98,255 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 184,682 | 99,186 | 184,682 | 99,186 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 183,138 | 97,642 | 183,138 | 97,642 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 291,077 | 205,498 | 9,096.16 | 6,421.81 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 182,787 | 97,177 | 182,787 | 97,177 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,737 | 265,627 | 351,737 | 265,627 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 909,516 | 823,437 | 28,422.38 | 25,732.41 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 360,905 | 274,795 | 360,905 | 274,795 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,817 | 275,707 | 361,817 | 275,707 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,252 | 11,026 | 96,252 | 11,026 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 509,383 | 423,773 | 5,093.83 | 4,237.73 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 315,806 | 230,087 | 9,868.94 | 7,190.22 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 459,803 | 374,193 | 4,598.03 | 3,741.93 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 458,886 | 373,276 | 4,588.86 | 3,732.76 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,259 | 11,033 | 96,259 | 11,033 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 399,606 | 311,995 | 399,606 | 311,995 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,107,163 | 2,020,642 | 21,071.63 | 20,206.42 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 351,023 | 264,913 | 351,023 | 264,913 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 360,191 | 274,081 | 360,191 | 274,081 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,399 | 268,289 | 354,399 | 268,289 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,829 | 99,719 | 185,829 | 99,719 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,102 | 266,992 | 353,102 | 266,992 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 186,000 | 99,890 | 186,000 | 99,890 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,428 | 10,202 | 95,428 | 10,202 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,208 | 266,098 | 352,208 | 266,098 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 360,896 | 274,786 | 360,896 | 274,786 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,840 | 268,730 | 354,840 | 268,730 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,785 | 99,675 | 185,785 | 99,675 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 824,555 | 738,590 | 25,767.34 | 23,080.94 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 509,186 | 423,576 | 5,091.86 | 4,235.76 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 458,556 | 372,946 | 4,585.56 | 3,729.46 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,728 | 266,618 | 352,728 | 266,618 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,401 | 275,291 | 361,401 | 275,291 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 509,001 | 423,391 | 5,090.01 | 4,233.91 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 507,947 | 422,337 | 5,079.47 | 4,223.37 |
| hash-map | stable | 10,000 | all_false | 1 / calls | 1 | 450,308 | 364,812 | 450,308 | 364,812 |
| hash-map | stable | 10,000 | all_true | 1 / calls | 1 | 41,206,480 | 41,120,984 | 41,206,480 | 41,120,984 |
| hash-map | stable | 10,000 | any_false | 1 / calls | 1 | 41,216,432 | 41,130,936 | 41,216,432 | 41,130,936 |
| hash-map | stable | 10,000 | any_true | 1 / calls | 1 | 26,658,952 | 26,573,456 | 26,658,952 | 26,573,456 |
| hash-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 128,325,820 | 127,462,495 | 12,832.58 | 12,746.25 |
| hash-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 3,776,632 | 3,690,299 | 118,019.75 | 115,321.84 |
| hash-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 185,541 | 99,900 | 185,541 | 99,900 |
| hash-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 184,767 | 99,126 | 184,767 | 99,126 |
| hash-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 36,507,743 | 36,422,133 | 3,650.77 | 3,642.21 |
| hash-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 41,457,741 | 41,372,131 | 4,145.77 | 4,137.21 |
| hash-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 436,231 | 350,235 | 436,231 | 350,235 |
| hash-map | stable | 10,000 | edit_miss_single | 1 / calls | 1 | 190,447 | 104,451 | 190,447 | 104,451 |
| hash-map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,487,762 | 4,401,284 | 140,242.56 | 137,540.12 |
| hash-map | stable | 10,000 | find_hit | 1 / calls | 1 | 26,653,983 | 26,568,487 | 26,653,983 | 26,568,487 |
| hash-map | stable | 10,000 | find_miss | 1 / calls | 1 | 41,205,971 | 41,120,361 | 41,205,971 | 41,120,361 |
| hash-map | stable | 10,000 | fold_full | 10,000 / entries | 1 | 42,165,913 | 42,080,303 | 4,216.59 | 4,208.03 |
| hash-map | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 41,435,967 | 41,350,357 | 4,143.60 | 4,135.04 |
| hash-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 781,428 | 695,953 | 24,419.62 | 21,748.53 |
| hash-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,404 | 99,908 | 185,404 | 99,908 |
| hash-map | stable | 10,000 | get_key_value_hit | 1 / calls | 1 | 186,615 | 100,974 | 186,615 | 100,974 |
| hash-map | stable | 10,000 | get_key_value_miss | 1 / calls | 1 | 185,392 | 99,751 | 185,392 | 99,751 |
| hash-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 667,136 | 581,661 | 20,848 | 18,176.91 |
| hash-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,536 | 99,040 | 184,536 | 99,040 |
| hash-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 434,876 | 348,880 | 434,876 | 348,880 |
| hash-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,333,630 | 4,247,266 | 135,425.94 | 132,727.06 |
| hash-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,936 | 518,940 | 604,936 | 518,940 |
| hash-map | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 605,448 | 519,452 | 605,448 | 519,452 |
| hash-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,372 | 11,146 | 96,372 | 11,146 |
| hash-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 41,495,140 | 41,409,530 | 4,149.51 | 4,140.95 |
| hash-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,866,419 | 1,780,668 | 58,325.59 | 55,645.88 |
| hash-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 36,505,460 | 36,419,850 | 3,650.55 | 3,641.99 |
| hash-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 36,458,065 | 36,372,455 | 3,645.81 | 3,637.25 |
| hash-map | stable | 10,000 | len | 1 / calls | 1 | 96,379 | 11,153 | 96,379 | 11,153 |
| hash-map | stable | 10,000 | new_empty | 1 / calls | 1 | 399,610 | 311,999 | 399,610 | 311,999 |
| hash-map | stable | 10,000 | populate | 10,000 / entry | 20 | 303,206,645 | 301,474,792 | 30,320.66 | 30,147.48 |
| hash-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 434,387 | 348,277 | 434,387 | 348,277 |
| hash-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 604,447 | 518,337 | 604,447 | 518,337 |
| hash-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 697,384 | 611,051 | 697,384 | 611,051 |
| hash-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,310 | 104,314 | 190,310 | 104,314 |
| hash-map | stable | 10,000 | replace_hit_single | 1 / calls | 1 | 436,241 | 350,245 | 436,241 | 350,245 |
| hash-map | stable | 10,000 | replace_miss_single | 1 / calls | 1 | 190,481 | 104,485 | 190,481 | 104,485 |
| hash-map | stable | 10,000 | storage | 1 / calls | 1 | 95,428 | 10,202 | 95,428 | 10,202 |
| hash-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 435,347 | 349,351 | 435,347 | 349,351 |
| hash-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 604,927 | 518,931 | 604,927 | 518,931 |
| hash-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 697,825 | 611,492 | 697,825 | 611,492 |
| hash-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 190,266 | 104,270 | 190,266 | 104,270 |
| hash-map | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 4,476,378 | 4,390,045 | 139,886.81 | 137,188.91 |
| hash-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 41,475,143 | 41,389,533 | 4,147.51 | 4,138.95 |
| hash-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 36,457,735 | 36,372,125 | 3,645.77 | 3,637.21 |
| hash-map | stable | 10,000 | upsert_existing_single | 1 / calls | 1 | 435,867 | 349,871 | 435,867 | 349,871 |
| hash-map | stable | 10,000 | upsert_new_single | 1 / calls | 1 | 605,432 | 519,436 | 605,432 | 519,436 |
| hash-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 41,455,158 | 41,369,548 | 4,145.52 | 4,136.95 |
| hash-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 41,397,726 | 41,312,116 | 4,139.77 | 4,131.21 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 284,708 | 199,212 | 284,708 | 199,212 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 451,865,316 | 451,779,820 | 451,865,316 | 451,779,820 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 451,965,268 | 451,879,772 | 451,965,268 | 451,879,772 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 140,067,284 | 139,981,788 | 140,067,284 | 139,981,788 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,771,182,564 | 6,762,721,935 | 67,711.83 | 67,627.22 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,710,298 | 5,623,965 | 178,446.81 | 175,748.91 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 186,528 | 100,887 | 186,528 | 100,887 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,670 | 100,029 | 185,670 | 100,029 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 404,897,133 | 404,811,523 | 4,048.97 | 4,048.12 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 454,397,131 | 454,311,521 | 4,543.97 | 4,543.12 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,498 | 353,502 | 439,498 | 353,502 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,600 | 106,604 | 192,600 | 106,604 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,079,756 | 5,993,278 | 189,992.38 | 187,289.94 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 140,043,344 | 139,957,848 | 140,043,344 | 139,957,848 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 451,864,807 | 451,779,197 | 451,864,807 | 451,779,197 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 461,464,749 | 461,379,139 | 4,614.65 | 4,613.79 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 454,164,803 | 454,079,193 | 4,541.65 | 4,540.79 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 892,634 | 807,159 | 27,894.81 | 25,223.72 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,391 | 100,895 | 186,391 | 100,895 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 187,602 | 101,961 | 187,602 | 101,961 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 186,295 | 100,654 | 186,295 | 100,654 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 693,147 | 607,672 | 21,660.84 | 18,989.75 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,439 | 99,943 | 185,439 | 99,943 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 438,143 | 352,147 | 438,143 | 352,147 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,731,724 | 6,645,360 | 210,366.38 | 207,667.50 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,801 | 681,805 | 767,801 | 681,805 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,680 | 983,215 | 1,069,680 | 983,215 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,372 | 11,146 | 96,372 | 11,146 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 454,763,976 | 454,678,366 | 4,547.64 | 4,546.78 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,674,707 | 2,589,091 | 83,584.59 | 80,909.09 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 404,864,296 | 404,778,686 | 4,048.64 | 4,047.79 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 404,397,455 | 404,311,845 | 4,043.97 | 4,043.12 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,379 | 11,153 | 96,379 | 11,153 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 399,610 | 311,999 | 399,610 | 311,999 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,463,268,620 | 6,446,295,307 | 64,632.69 | 64,462.95 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,654 | 351,544 | 437,654 | 351,544 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 767,312 | 681,202 | 767,312 | 681,202 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,150 | 595,154 | 681,150 | 595,154 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,463 | 106,467 | 192,463 | 106,467 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,508 | 353,512 | 439,508 | 353,512 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,634 | 106,638 | 192,634 | 106,638 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,428 | 10,202 | 95,428 | 10,202 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,614 | 352,618 | 438,614 | 352,618 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 767,792 | 681,796 | 767,792 | 681,796 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,591 | 595,595 | 681,591 | 595,595 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,419 | 106,423 | 192,419 | 106,423 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,074,007 | 5,987,674 | 189,812.72 | 187,114.81 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 454,563,979 | 454,478,369 | 4,545.64 | 4,544.78 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 404,397,125 | 404,311,515 | 4,043.97 | 4,043.12 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,134 | 353,138 | 439,134 | 353,138 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,299 | 682,303 | 768,299 | 682,303 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 454,363,994 | 454,278,384 | 4,543.64 | 4,542.78 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 453,797,116 | 453,711,506 | 4,537.97 | 4,537.12 |
| hash-set | retained | 100 | all_false | 1 / calls | 1 | 109,753 | 24,479 | 109,753 | 24,479 |
| hash-set | retained | 100 | all_true | 1 / calls | 1 | 321,879 | 236,605 | 321,879 | 236,605 |
| hash-set | retained | 100 | any_false | 1 / calls | 1 | 321,921 | 236,647 | 321,921 | 236,647 |
| hash-set | retained | 100 | any_true | 1 / calls | 1 | 119,307 | 34,033 | 119,307 | 34,033 |
| hash-set | retained | 100 | clear_all_bounded | 100 / entries | 1 | 689,441 | 603,341 | 6,894.41 | 6,033.41 |
| hash-set | retained | 100 | clear_step32 | 32 / entries | 1 | 344,798 | 258,698 | 10,774.94 | 8,084.31 |
| hash-set | retained | 100 | contains_hit_batch32 | 32 / keys | 1 | 195,789 | 110,546 | 6,118.41 | 3,454.56 |
| hash-set | retained | 100 | contains_hit_single | 1 / calls | 1 | 99,841 | 14,567 | 99,841 | 14,567 |
| hash-set | retained | 100 | contains_miss_batch32 | 32 / keys | 1 | 177,773 | 92,530 | 5,555.41 | 2,891.56 |
| hash-set | retained | 100 | contains_miss_single | 1 / calls | 1 | 99,110 | 13,836 | 99,110 | 13,836 |
| hash-set | retained | 100 | extend_mixed32 | 32 / entries | 1 | 551,180 | 465,551 | 17,224.38 | 14,548.47 |
| hash-set | retained | 100 | find_hit | 1 / calls | 1 | 119,312 | 34,038 | 119,312 | 34,038 |
| hash-set | retained | 100 | find_miss | 1 / calls | 1 | 321,929 | 236,655 | 321,929 | 236,655 |
| hash-set | retained | 100 | fold_full | 100 / entries | 1 | 321,190 | 235,916 | 3,211.90 | 2,359.16 |
| hash-set | retained | 100 | for_each_full | 100 / entries | 1 | 322,073 | 236,799 | 3,220.73 | 2,367.99 |
| hash-set | retained | 100 | get_hit_single | 1 / calls | 1 | 99,921 | 14,647 | 99,921 | 14,647 |
| hash-set | retained | 100 | get_miss_single | 1 / calls | 1 | 99,119 | 13,845 | 99,119 | 13,845 |
| hash-set | retained | 100 | insert_existing_single | 1 / calls | 1 | 102,975 | 17,201 | 102,975 | 17,201 |
| hash-set | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 724,137 | 638,394 | 22,629.28 | 19,949.81 |
| hash-set | retained | 100 | insert_new_single | 1 / calls | 1 | 197,606 | 111,832 | 197,606 | 111,832 |
| hash-set | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 198,465 | 112,691 | 198,465 | 112,691 |
| hash-set | retained | 100 | is_empty | 1 / calls | 1 | 95,268 | 10,378 | 95,268 | 10,378 |
| hash-set | retained | 100 | iter_full | 100 / entries | 1 | 321,998 | 236,724 | 3,219.98 | 2,367.24 |
| hash-set | retained | 100 | iter_prefix32 | 32 / entries | 1 | 182,058 | 96,805 | 5,689.31 | 3,025.16 |
| hash-set | retained | 100 | len | 1 / calls | 1 | 95,277 | 10,387 | 95,277 | 10,387 |
| hash-set | retained | 100 | new_empty | 1 / calls | 1 | 247,229 | 159,954 | 247,229 | 159,954 |
| hash-set | retained | 100 | populate | 100 / entry | 1 | 2,027,946 | 1,941,732 | 20,279.46 | 19,417.32 |
| hash-set | retained | 100 | remove_hit_single | 1 / calls | 1 | 190,944 | 105,170 | 190,944 | 105,170 |
| hash-set | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,049 | 16,275 | 102,049 | 16,275 |
| hash-set | retained | 100 | storage | 1 / calls | 1 | 94,462 | 9,572 | 94,462 | 9,572 |
| hash-set | retained | 100 | take_hit_single | 1 / calls | 1 | 193,943 | 108,169 | 193,943 | 108,169 |
| hash-set | retained | 100 | take_miss_single | 1 / calls | 1 | 98,415 | 12,641 | 98,415 | 12,641 |
| hash-set | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 551,110 | 465,481 | 17,222.19 | 14,546.28 |
| hash-set | retained | 100 | try_next_full | 100 / entries | 1 | 321,008 | 235,734 | 3,210.08 | 2,357.34 |
| hash-set | retained | 10,000 | all_false | 1 / calls | 1 | 523,652 | 438,378 | 523,652 | 438,378 |
| hash-set | retained | 10,000 | all_true | 1 / calls | 1 | 29,762,922 | 29,677,648 | 29,762,922 | 29,677,648 |
| hash-set | retained | 10,000 | any_false | 1 / calls | 1 | 29,772,864 | 29,687,590 | 29,772,864 | 29,687,590 |
| hash-set | retained | 10,000 | any_true | 1 / calls | 1 | 19,554,215 | 19,468,941 | 19,554,215 | 19,468,941 |
| hash-set | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 128,229,628 | 127,368,628 | 12,822.96 | 12,736.86 |
| hash-set | retained | 10,000 | clear_step32 | 32 / entries | 1 | 3,307,842 | 3,221,742 | 103,370.06 | 100,679.44 |
| hash-set | retained | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 2,625,174 | 2,540,045 | 82,036.69 | 79,376.41 |
| hash-set | retained | 10,000 | contains_hit_single | 1 / calls | 1 | 340,631 | 255,357 | 340,631 | 255,357 |
| hash-set | retained | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 1,883,447 | 1,798,318 | 58,857.72 | 56,197.44 |
| hash-set | retained | 10,000 | contains_miss_single | 1 / calls | 1 | 260,110 | 174,836 | 260,110 | 174,836 |
| hash-set | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,706,413 | 3,620,281 | 115,825.41 | 113,133.78 |
| hash-set | retained | 10,000 | find_hit | 1 / calls | 1 | 19,554,220 | 19,468,946 | 19,554,220 | 19,468,946 |
| hash-set | retained | 10,000 | find_miss | 1 / calls | 1 | 29,772,872 | 29,687,598 | 29,772,872 | 29,687,598 |
| hash-set | retained | 10,000 | fold_full | 10,000 / entries | 1 | 29,762,113 | 29,676,839 | 2,976.21 | 2,967.68 |
| hash-set | retained | 10,000 | for_each_full | 10,000 / entries | 1 | 29,842,196 | 29,756,922 | 2,984.22 | 2,975.69 |
| hash-set | retained | 10,000 | get_hit_single | 1 / calls | 1 | 340,711 | 255,437 | 340,711 | 255,437 |
| hash-set | retained | 10,000 | get_miss_single | 1 / calls | 1 | 260,119 | 174,845 | 260,119 | 174,845 |
| hash-set | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 345,982 | 260,208 | 345,982 | 260,208 |
| hash-set | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,596,928 | 4,510,942 | 143,654 | 140,966.94 |
| hash-set | retained | 10,000 | insert_new_single | 1 / calls | 1 | 601,113 | 515,339 | 601,113 | 515,339 |
| hash-set | retained | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 601,402 | 515,628 | 601,402 | 515,628 |
| hash-set | retained | 10,000 | is_empty | 1 / calls | 1 | 95,388 | 10,498 | 95,388 | 10,498 |
| hash-set | retained | 10,000 | iter_full | 10,000 / entries | 1 | 29,911,421 | 29,826,147 | 2,991.14 | 2,982.61 |
| hash-set | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,644,991 | 1,559,717 | 51,405.97 | 48,741.16 |
| hash-set | retained | 10,000 | len | 1 / calls | 1 | 95,397 | 10,507 | 95,397 | 10,507 |
| hash-set | retained | 10,000 | new_empty | 1 / calls | 1 | 732,731 | 645,456 | 732,731 | 645,456 |
| hash-set | retained | 10,000 | populate | 10,000 / entry | 20 | 286,946,435 | 285,223,519 | 28,694.64 | 28,522.35 |
| hash-set | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 692,536 | 606,436 | 692,536 | 606,436 |
| hash-set | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 265,781 | 180,007 | 265,781 | 180,007 |
| hash-set | retained | 10,000 | storage | 1 / calls | 1 | 94,462 | 9,572 | 94,462 | 9,572 |
| hash-set | retained | 10,000 | take_hit_single | 1 / calls | 1 | 696,331 | 610,231 | 696,331 | 610,231 |
| hash-set | retained | 10,000 | take_miss_single | 1 / calls | 1 | 259,421 | 173,647 | 259,421 | 173,647 |
| hash-set | retained | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,705,033 | 3,618,933 | 115,782.28 | 113,091.66 |
| hash-set | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 29,811,431 | 29,726,157 | 2,981.14 | 2,972.62 |
| hash-set | retained | 100,000 | all_false | 1 / calls | 1 | 439,966 | 354,692 | 439,966 | 354,692 |
| hash-set | retained | 100,000 | all_true | 1 / calls | 1 | 331,479,520 | 331,394,246 | 331,479,520 | 331,394,246 |
| hash-set | retained | 100,000 | any_false | 1 / calls | 1 | 331,579,462 | 331,494,188 | 331,579,462 | 331,494,188 |
| hash-set | retained | 100,000 | any_true | 1 / calls | 1 | 109,804,513 | 109,719,239 | 109,804,513 | 109,719,239 |
| hash-set | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,780,744,027 | 6,772,306,227 | 67,807.44 | 67,723.06 |
| hash-set | retained | 100,000 | clear_step32 | 32 / entries | 1 | 5,400,651 | 5,314,551 | 168,770.34 | 166,079.72 |
| hash-set | retained | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 6,640,796 | 6,555,667 | 207,524.88 | 204,864.59 |
| hash-set | retained | 100,000 | contains_hit_single | 1 / calls | 1 | 421,131 | 335,857 | 421,131 | 335,857 |
| hash-set | retained | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 4,136,309 | 4,051,180 | 129,259.66 | 126,599.38 |
| hash-set | retained | 100,000 | contains_miss_single | 1 / calls | 1 | 340,526 | 255,252 | 340,526 | 255,252 |
| hash-set | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 7,286,561 | 7,200,429 | 227,705.03 | 225,013.41 |
| hash-set | retained | 100,000 | find_hit | 1 / calls | 1 | 109,804,518 | 109,719,244 | 109,804,518 | 109,719,244 |
| hash-set | retained | 100,000 | find_miss | 1 / calls | 1 | 331,579,470 | 331,494,196 | 331,579,470 | 331,494,196 |
| hash-set | retained | 100,000 | fold_full | 100,000 / entries | 1 | 331,478,711 | 331,393,437 | 3,314.79 | 3,313.93 |
| hash-set | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 332,278,794 | 332,193,520 | 3,322.79 | 3,321.94 |
| hash-set | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,211 | 335,937 | 421,211 | 335,937 |
| hash-set | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,535 | 255,261 | 340,535 | 255,261 |
| hash-set | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 428,149 | 342,375 | 428,149 | 342,375 |
| hash-set | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,539,191 | 7,453,205 | 235,599.72 | 232,912.66 |
| hash-set | retained | 100,000 | insert_new_single | 1 / calls | 1 | 683,268 | 597,494 | 683,268 | 597,494 |
| hash-set | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 832,435 | 746,203 | 832,435 | 746,203 |
| hash-set | retained | 100,000 | is_empty | 1 / calls | 1 | 95,388 | 10,498 | 95,388 | 10,498 |
| hash-set | retained | 100,000 | iter_full | 100,000 / entries | 1 | 332,978,019 | 332,892,745 | 3,329.78 | 3,328.93 |
| hash-set | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,693,363 | 2,608,089 | 84,167.59 | 81,502.78 |
| hash-set | retained | 100,000 | len | 1 / calls | 1 | 95,397 | 10,507 | 95,397 | 10,507 |
| hash-set | retained | 100,000 | new_empty | 1 / calls | 1 | 567,094 | 479,819 | 567,094 | 479,819 |
| hash-set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,269,002,707 | 6,252,118,120 | 62,690.03 | 62,521.18 |
| hash-set | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,783 | 591,009 | 676,783 | 591,009 |
| hash-set | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,447 | 261,673 | 347,447 | 261,673 |
| hash-set | retained | 100,000 | storage | 1 / calls | 1 | 94,462 | 9,572 | 94,462 | 9,572 |
| hash-set | retained | 100,000 | take_hit_single | 1 / calls | 1 | 681,081 | 595,307 | 681,081 | 595,307 |
| hash-set | retained | 100,000 | take_miss_single | 1 / calls | 1 | 339,840 | 254,066 | 339,840 | 254,066 |
| hash-set | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 7,287,676 | 7,201,576 | 227,739.88 | 225,049.25 |
| hash-set | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 331,978,029 | 331,892,755 | 3,319.78 | 3,318.93 |
| hash-set | stable | 100 | all_false | 1 / calls | 1 | 193,661 | 108,051 | 193,661 | 108,051 |
| hash-set | stable | 100 | all_true | 1 / calls | 1 | 436,197 | 350,587 | 436,197 | 350,587 |
| hash-set | stable | 100 | any_false | 1 / calls | 1 | 436,239 | 350,629 | 436,239 | 350,629 |
| hash-set | stable | 100 | any_true | 1 / calls | 1 | 204,616 | 119,006 | 204,616 | 119,006 |
| hash-set | stable | 100 | clear_all_bounded | 100 / entries | 1 | 833,141 | 746,705 | 8,331.41 | 7,467.05 |
| hash-set | stable | 100 | clear_step32 | 32 / entries | 1 | 501,745 | 415,309 | 15,679.53 | 12,978.41 |
| hash-set | stable | 100 | contains_hit_batch32 | 32 / keys | 1 | 312,129 | 226,550 | 9,754.03 | 7,079.69 |
| hash-set | stable | 100 | contains_hit_single | 1 / calls | 1 | 183,628 | 98,018 | 183,628 | 98,018 |
| hash-set | stable | 100 | contains_miss_batch32 | 32 / keys | 1 | 289,793 | 204,214 | 9,056.03 | 6,381.69 |
| hash-set | stable | 100 | contains_miss_single | 1 / calls | 1 | 182,762 | 97,152 | 182,762 | 97,152 |
| hash-set | stable | 100 | extend_mixed32 | 32 / entries | 1 | 737,550 | 651,585 | 23,048.44 | 20,362.03 |
| hash-set | stable | 100 | find_hit | 1 / calls | 1 | 204,621 | 119,011 | 204,621 | 119,011 |
| hash-set | stable | 100 | find_miss | 1 / calls | 1 | 436,247 | 350,637 | 436,247 | 350,637 |
| hash-set | stable | 100 | fold_full | 100 / entries | 1 | 435,508 | 349,898 | 4,355.08 | 3,498.98 |
| hash-set | stable | 100 | for_each_full | 100 / entries | 1 | 436,391 | 350,781 | 4,363.91 | 3,507.81 |
| hash-set | stable | 100 | get_hit_single | 1 / calls | 1 | 183,708 | 98,098 | 183,708 | 98,098 |
| hash-set | stable | 100 | get_miss_single | 1 / calls | 1 | 182,771 | 97,161 | 182,771 | 97,161 |
| hash-set | stable | 100 | insert_existing_single | 1 / calls | 1 | 186,918 | 100,808 | 186,918 | 100,808 |
| hash-set | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 890,277 | 804,198 | 27,821.16 | 25,131.19 |
| hash-set | stable | 100 | insert_new_single | 1 / calls | 1 | 360,333 | 274,223 | 360,333 | 274,223 |
| hash-set | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,243 | 275,133 | 361,243 | 275,133 |
| hash-set | stable | 100 | is_empty | 1 / calls | 1 | 96,254 | 11,028 | 96,254 | 11,028 |
| hash-set | stable | 100 | iter_full | 100 / entries | 1 | 436,316 | 350,706 | 4,363.16 | 3,507.06 |
| hash-set | stable | 100 | iter_prefix32 | 32 / entries | 1 | 274,351 | 188,622 | 8,573.47 | 5,894.44 |
| hash-set | stable | 100 | len | 1 / calls | 1 | 96,263 | 11,037 | 96,263 | 11,037 |
| hash-set | stable | 100 | new_empty | 1 / calls | 1 | 399,630 | 312,019 | 399,630 | 312,019 |
| hash-set | stable | 100 | populate | 100 / entry | 1 | 2,065,674 | 1,979,236 | 20,656.74 | 19,792.36 |
| hash-set | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,308 | 268,198 | 354,308 | 268,198 |
| hash-set | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,857 | 99,747 | 185,857 | 99,747 |
| hash-set | stable | 100 | storage | 1 / calls | 1 | 95,448 | 10,222 | 95,448 | 10,222 |
| hash-set | stable | 100 | take_hit_single | 1 / calls | 1 | 358,354 | 272,244 | 358,354 | 272,244 |
| hash-set | stable | 100 | take_miss_single | 1 / calls | 1 | 182,223 | 96,113 | 182,223 | 96,113 |
| hash-set | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 737,451 | 651,486 | 23,045.34 | 20,358.94 |
| hash-set | stable | 100 | try_next_full | 100 / entries | 1 | 435,326 | 349,716 | 4,353.26 | 3,497.16 |
| hash-set | stable | 10,000 | all_false | 1 / calls | 1 | 448,238 | 362,742 | 448,238 | 362,742 |
| hash-set | stable | 10,000 | all_true | 1 / calls | 1 | 34,036,478 | 33,950,982 | 34,036,478 | 33,950,982 |
| hash-set | stable | 10,000 | any_false | 1 / calls | 1 | 34,046,420 | 33,960,924 | 34,046,420 | 33,960,924 |
| hash-set | stable | 10,000 | any_true | 1 / calls | 1 | 22,227,952 | 22,142,456 | 22,227,952 | 22,142,456 |
| hash-set | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 127,086,430 | 126,223,105 | 12,708.64 | 12,622.31 |
| hash-set | stable | 10,000 | clear_step32 | 32 / entries | 1 | 3,772,725 | 3,686,392 | 117,897.66 | 115,199.75 |
| hash-set | stable | 10,000 | contains_hit_batch32 | 32 / keys | 1 | 773,360 | 687,885 | 24,167.50 | 21,496.41 |
| hash-set | stable | 10,000 | contains_hit_single | 1 / calls | 1 | 185,167 | 99,671 | 185,167 | 99,671 |
| hash-set | stable | 10,000 | contains_miss_batch32 | 32 / keys | 1 | 665,852 | 580,377 | 20,807.88 | 18,136.78 |
| hash-set | stable | 10,000 | contains_miss_single | 1 / calls | 1 | 184,511 | 99,015 | 184,511 | 99,015 |
| hash-set | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,200,665 | 3,114,187 | 100,020.78 | 97,318.34 |
| hash-set | stable | 10,000 | find_hit | 1 / calls | 1 | 22,227,957 | 22,142,461 | 22,227,957 | 22,142,461 |
| hash-set | stable | 10,000 | find_miss | 1 / calls | 1 | 34,046,428 | 33,960,932 | 34,046,428 | 33,960,932 |
| hash-set | stable | 10,000 | fold_full | 10,000 / entries | 1 | 34,035,903 | 33,950,293 | 3,403.59 | 3,395.03 |
| hash-set | stable | 10,000 | for_each_full | 10,000 / entries | 1 | 34,115,986 | 34,030,376 | 3,411.60 | 3,403.04 |
| hash-set | stable | 10,000 | get_hit_single | 1 / calls | 1 | 185,247 | 99,751 | 185,247 | 99,751 |
| hash-set | stable | 10,000 | get_miss_single | 1 / calls | 1 | 184,520 | 99,024 | 184,520 | 99,024 |
| hash-set | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 190,674 | 104,678 | 190,674 | 104,678 |
| hash-set | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 4,314,072 | 4,227,708 | 134,814.75 | 132,115.88 |
| hash-set | stable | 10,000 | insert_new_single | 1 / calls | 1 | 604,364 | 518,368 | 604,364 | 518,368 |
| hash-set | stable | 10,000 | insert_partition_boundary_probe | 1 / calls | 1 | 604,878 | 518,882 | 604,878 | 518,882 |
| hash-set | stable | 10,000 | is_empty | 1 / calls | 1 | 96,374 | 11,148 | 96,374 | 11,148 |
| hash-set | stable | 10,000 | iter_full | 10,000 / entries | 1 | 34,185,211 | 34,099,601 | 3,418.52 | 3,409.96 |
| hash-set | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,823,169 | 1,737,704 | 56,974.03 | 54,303.25 |
| hash-set | stable | 10,000 | len | 1 / calls | 1 | 96,383 | 11,157 | 96,383 | 11,157 |
| hash-set | stable | 10,000 | new_empty | 1 / calls | 1 | 399,634 | 312,023 | 399,634 | 312,023 |
| hash-set | stable | 10,000 | populate | 10,000 / entry | 20 | 297,386,777 | 295,656,760 | 29,738.68 | 29,565.68 |
| hash-set | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 697,319 | 610,986 | 697,319 | 610,986 |
| hash-set | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 190,338 | 104,342 | 190,338 | 104,342 |
| hash-set | stable | 10,000 | storage | 1 / calls | 1 | 95,448 | 10,222 | 95,448 | 10,222 |
| hash-set | stable | 10,000 | take_hit_single | 1 / calls | 1 | 703,135 | 616,802 | 703,135 | 616,802 |
| hash-set | stable | 10,000 | take_miss_single | 1 / calls | 1 | 183,978 | 97,982 | 183,978 | 97,982 |
| hash-set | stable | 10,000 | try_extend_mixed32 | 32 / entries | 1 | 3,192,277 | 3,105,944 | 99,758.66 | 97,060.75 |
| hash-set | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 34,085,221 | 33,999,611 | 3,408.52 | 3,399.96 |
| hash-set | stable | 100,000 | all_false | 1 / calls | 1 | 284,096 | 198,600 | 284,096 | 198,600 |
| hash-set | stable | 100,000 | all_true | 1 / calls | 1 | 380,166,870 | 380,081,374 | 380,166,870 | 380,081,374 |
| hash-set | stable | 100,000 | any_false | 1 / calls | 1 | 380,266,812 | 380,181,316 | 380,266,812 | 380,181,316 |
| hash-set | stable | 100,000 | any_true | 1 / calls | 1 | 122,034,479 | 121,948,983 | 122,034,479 | 121,948,983 |
| hash-set | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 6,758,788,542 | 6,750,327,913 | 67,587.89 | 67,503.28 |
| hash-set | stable | 100,000 | clear_step32 | 32 / entries | 1 | 5,706,391 | 5,620,058 | 178,324.72 | 175,626.81 |
| hash-set | stable | 100,000 | contains_hit_batch32 | 32 / keys | 1 | 884,566 | 799,091 | 27,642.69 | 24,971.59 |
| hash-set | stable | 100,000 | contains_hit_single | 1 / calls | 1 | 186,154 | 100,658 | 186,154 | 100,658 |
| hash-set | stable | 100,000 | contains_miss_batch32 | 32 / keys | 1 | 691,863 | 606,388 | 21,620.72 | 18,949.62 |
| hash-set | stable | 100,000 | contains_miss_single | 1 / calls | 1 | 185,414 | 99,918 | 185,414 | 99,918 |
| hash-set | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,833,845 | 3,747,367 | 119,807.66 | 117,105.22 |
| hash-set | stable | 100,000 | find_hit | 1 / calls | 1 | 122,034,484 | 121,948,988 | 122,034,484 | 121,948,988 |
| hash-set | stable | 100,000 | find_miss | 1 / calls | 1 | 380,266,820 | 380,181,324 | 380,266,820 | 380,181,324 |
| hash-set | stable | 100,000 | fold_full | 100,000 / entries | 1 | 380,166,295 | 380,080,685 | 3,801.66 | 3,800.81 |
| hash-set | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 380,966,378 | 380,880,768 | 3,809.66 | 3,808.81 |
| hash-set | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,234 | 100,738 | 186,234 | 100,738 |
| hash-set | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,423 | 99,927 | 185,423 | 99,927 |
| hash-set | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 193,328 | 107,332 | 193,328 | 107,332 |
| hash-set | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,711,555 | 6,625,191 | 209,736.09 | 207,037.22 |
| hash-set | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,231 | 681,235 | 767,231 | 681,235 |
| hash-set | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,101 | 982,636 | 1,069,101 | 982,636 |
| hash-set | stable | 100,000 | is_empty | 1 / calls | 1 | 96,374 | 11,148 | 96,374 | 11,148 |
| hash-set | stable | 100,000 | iter_full | 100,000 / entries | 1 | 381,665,603 | 381,579,993 | 3,816.66 | 3,815.80 |
| hash-set | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,631,604 | 2,546,139 | 82,237.62 | 79,566.84 |
| hash-set | stable | 100,000 | len | 1 / calls | 1 | 96,383 | 11,157 | 96,383 | 11,157 |
| hash-set | stable | 100,000 | new_empty | 1 / calls | 1 | 399,634 | 312,023 | 399,634 | 312,023 |
| hash-set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,401,094,568 | 6,384,140,084 | 64,010.95 | 63,841.40 |
| hash-set | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 681,059 | 595,063 | 681,059 | 595,063 |
| hash-set | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,491 | 106,495 | 192,491 | 106,495 |
| hash-set | stable | 100,000 | storage | 1 / calls | 1 | 95,448 | 10,222 | 95,448 | 10,222 |
| hash-set | stable | 100,000 | take_hit_single | 1 / calls | 1 | 847,865 | 761,869 | 847,865 | 761,869 |
| hash-set | stable | 100,000 | take_miss_single | 1 / calls | 1 | 184,884 | 98,888 | 184,884 | 98,888 |
| hash-set | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 3,829,974 | 3,743,641 | 119,686.69 | 116,988.78 |
| hash-set | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 380,665,613 | 380,580,003 | 3,806.66 | 3,805.80 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 95,250 | 10,360 | 95,250 | 10,360 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 171,148 | 86,258 | 5,348.38 | 2,695.56 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 97,242 | 12,352 | 97,242 | 12,352 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 95,537 | 10,647 | 95,537 | 10,647 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 95,198 | 10,308 | 95,198 | 10,308 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 123,270 | 38,380 | 2,417.06 | 752.55 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 148,199 | 63,309 | 1,481.99 | 633.09 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,263 | 38,373 | 2,416.92 | 752.41 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 148,192 | 63,302 | 1,481.92 | 633.02 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,285 | 38,395 | 2,417.35 | 752.84 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,214 | 63,324 | 1,482.14 | 633.24 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 96,179 | 11,289 | 96,179 | 11,289 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,839 | 27,949 | 3,526.22 | 873.41 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 146,396 | 61,506 | 1,463.96 | 615.06 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,173 | 27,283 | 3,505.41 | 852.59 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,319 | 17,429 | 3,197.47 | 544.66 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 97,080 | 12,190 | 97,080 | 12,190 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 96,795 | 11,905 | 96,795 | 11,905 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 146,179 | 61,289 | 1,461.79 | 612.89 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,258 | 27,368 | 3,508.06 | 855.25 |
| history-ring | retained | 100 | len | 1 / call | 1 | 95,205 | 10,315 | 95,205 | 10,315 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 95,326 | 10,436 | 95,326 | 10,436 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 587,898 | 502,498 | 5,878.98 | 5,024.98 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 324,046 | 238,518 | 10,126.44 | 7,453.69 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 178,712 | 93,184 | 178,712 | 93,184 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 96,548 | 11,658 | 96,548 | 11,658 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,493 | 17,603 | 3,202.91 | 550.09 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,055 | 14,165 | 12,381.88 | 1,770.62 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 95,370 | 10,480 | 95,370 | 10,480 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 347,264 | 262,374 | 10,852 | 8,199.19 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 177,604 | 92,714 | 177,604 | 92,714 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 95,537 | 10,647 | 95,537 | 10,647 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 95,318 | 10,428 | 95,318 | 10,428 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,742,642 | 2,657,752 | 548.42 | 531.44 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,387,361 | 5,302,471 | 538.74 | 530.25 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,742,635 | 2,657,745 | 548.42 | 531.44 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,387,354 | 5,302,464 | 538.74 | 530.25 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,742,657 | 2,657,767 | 548.42 | 531.45 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,387,376 | 5,302,486 | 538.74 | 530.25 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 96,179 | 11,289 | 96,179 | 11,289 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 193,201 | 108,311 | 6,037.53 | 3,384.72 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,296,458 | 5,211,568 | 529.65 | 521.16 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 112,173 | 27,283 | 3,505.41 | 852.59 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 182,594 | 97,704 | 5,706.06 | 3,053.25 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 177,442 | 92,552 | 177,442 | 92,552 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 177,157 | 92,267 | 177,157 | 92,267 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,187,341 | 5,102,451 | 518.73 | 510.25 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 192,620 | 107,730 | 6,019.38 | 3,366.56 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 95,325 | 10,435 | 95,325 | 10,435 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 95,326 | 10,436 | 95,326 | 10,436 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 45,471,753 | 43,763,875 | 4,547.18 | 4,376.39 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 488,314 | 402,786 | 15,259.81 | 12,587.06 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 348,255 | 262,727 | 348,255 | 262,727 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 96,548 | 11,658 | 96,548 | 11,658 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 182,768 | 97,878 | 5,711.50 | 3,058.69 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,055 | 94,165 | 22,381.88 | 11,770.62 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 95,370 | 10,480 | 95,370 | 10,480 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,398,124 | 1,313,234 | 43,691.38 | 41,038.56 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,966 | 173,076 | 257,966 | 173,076 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,537 | 10,647 | 95,537 | 10,647 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 95,318 | 10,428 | 95,318 | 10,428 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,310,768 | 26,225,878 | 526.20 | 524.51 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,603,195 | 52,518,305 | 526.03 | 525.18 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,310,761 | 26,225,871 | 526.20 | 524.51 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,603,188 | 52,518,298 | 526.03 | 525.18 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,310,783 | 26,225,893 | 526.21 | 524.51 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,603,210 | 52,518,320 | 526.03 | 525.18 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,179 | 11,289 | 96,179 | 11,289 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,563 | 188,673 | 8,548.84 | 5,896.03 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,702,292 | 51,617,402 | 517.02 | 516.17 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,173 | 27,283 | 3,505.41 | 852.59 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,514 | 177,624 | 8,203.56 | 5,550.75 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,804 | 172,914 | 257,804 | 172,914 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,519 | 172,629 | 257,519 | 172,629 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,603,175 | 50,518,285 | 506.03 | 505.18 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,982 | 188,092 | 8,530.69 | 5,877.88 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 95,325 | 10,435 | 95,325 | 10,435 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 95,326 | 10,436 | 95,326 | 10,436 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 484,808,813 | 468,071,943 | 4,848.09 | 4,680.72 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 647,411 | 561,883 | 20,231.59 | 17,558.84 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 338,712 | 253,184 | 338,712 | 253,184 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 96,548 | 11,658 | 96,548 | 11,658 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,688 | 177,798 | 8,209 | 5,556.19 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,055 | 94,165 | 22,381.88 | 11,770.62 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 96,083 | 10,971 | 96,083 | 10,971 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,676 | 166,450 | 7,864.88 | 5,201.56 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 177,891 | 92,779 | 177,891 | 92,779 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 96,259 | 11,147 | 96,259 | 11,147 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 96,031 | 10,919 | 96,031 | 10,919 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 208,981 | 123,869 | 4,097.67 | 2,428.80 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 238,869 | 153,757 | 2,388.69 | 1,537.57 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,974 | 123,862 | 4,097.53 | 2,428.67 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,862 | 153,750 | 2,388.62 | 1,537.50 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 208,992 | 123,871 | 4,097.88 | 2,428.84 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,880 | 153,759 | 2,388.80 | 1,537.59 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 177,038 | 91,812 | 177,038 | 91,812 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,818 | 111,592 | 6,150.56 | 3,487.25 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 237,291 | 152,065 | 2,372.91 | 1,520.65 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,240 | 111,014 | 6,132.50 | 3,469.19 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,835 | 99,615 | 5,776.09 | 3,112.97 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 177,626 | 92,514 | 177,626 | 92,514 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 177,566 | 92,340 | 177,566 | 92,340 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,849 | 151,737 | 2,368.49 | 1,517.37 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,237 | 111,011 | 6,132.41 | 3,469.09 |
| history-ring | stable | 100 | len | 1 / call | 1 | 96,038 | 10,926 | 96,038 | 10,926 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 96,039 | 10,927 | 96,039 | 10,927 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 96,048 | 10,936 | 96,048 | 10,936 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 723,019 | 637,283 | 7,230.19 | 6,372.83 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 475,477 | 389,613 | 14,858.66 | 12,175.41 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 339,342 | 253,592 | 339,342 | 253,592 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 177,407 | 92,181 | 177,407 | 92,181 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 185,009 | 99,789 | 5,781.53 | 3,118.41 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,844 | 94,631 | 22,480.50 | 11,828.88 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 96,317 | 11,091 | 96,317 | 11,091 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 344,133 | 258,907 | 10,754.16 | 8,090.84 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 178,390 | 93,164 | 178,390 | 93,164 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 96,484 | 11,258 | 96,484 | 11,258 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 96,265 | 11,039 | 96,265 | 11,039 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,324,876 | 3,239,650 | 664.84 | 647.80 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,390,764 | 6,305,538 | 639.08 | 630.55 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,324,869 | 3,239,643 | 664.84 | 647.80 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,390,757 | 6,305,531 | 639.08 | 630.55 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,324,666 | 3,239,554 | 664.80 | 647.78 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,390,554 | 6,305,442 | 639.06 | 630.54 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 177,038 | 91,812 | 177,038 | 91,812 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 277,092 | 191,866 | 8,659.12 | 5,995.81 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,299,861 | 6,214,635 | 629.99 | 621.46 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 196,240 | 111,014 | 6,132.50 | 3,469.19 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 264,515 | 179,289 | 8,266.09 | 5,602.78 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 178,125 | 92,899 | 178,125 | 92,899 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 177,840 | 92,614 | 177,840 | 92,614 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,190,744 | 6,105,518 | 619.07 | 610.55 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 276,511 | 191,285 | 8,640.97 | 5,977.66 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 96,272 | 11,046 | 96,272 | 11,046 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 96,264 | 11,038 | 96,264 | 11,038 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 96,273 | 11,047 | 96,273 | 11,047 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 45,577,915 | 43,862,977 | 4,557.79 | 4,386.30 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 639,018 | 553,154 | 19,969.31 | 17,286.06 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 508,005 | 422,141 | 508,005 | 422,141 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 177,407 | 92,181 | 177,407 | 92,181 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 264,689 | 179,463 | 8,271.53 | 5,608.22 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 179,959 | 94,847 | 22,494.88 | 11,855.88 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 96,317 | 11,091 | 96,317 | 11,091 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,353 | 827,127 | 28,511.03 | 25,847.72 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,664 | 173,438 | 258,664 | 173,438 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,484 | 11,258 | 96,484 | 11,258 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 96,265 | 11,039 | 96,265 | 11,039 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,404,186 | 31,318,960 | 628.07 | 626.37 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,629,054 | 62,543,828 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,404,179 | 31,318,953 | 628.07 | 626.37 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,629,047 | 62,543,821 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,403,976 | 31,318,864 | 628.07 | 626.36 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,628,844 | 62,543,732 | 626.29 | 625.44 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 177,038 | 91,812 | 177,038 | 91,812 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,366 | 192,140 | 8,667.69 | 6,004.38 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,728,151 | 61,642,925 | 617.28 | 616.43 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,240 | 111,014 | 6,132.50 | 3,469.19 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,316 | 179,090 | 8,259.88 | 5,596.56 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,399 | 173,173 | 258,399 | 173,173 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 258,114 | 172,888 | 258,114 | 172,888 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,629,034 | 60,543,808 | 606.29 | 605.44 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,785 | 191,559 | 8,649.53 | 5,986.22 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 96,272 | 11,046 | 96,272 | 11,046 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 96,264 | 11,038 | 96,264 | 11,038 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 96,273 | 11,047 | 96,273 | 11,047 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 493,914,800 | 477,108,214 | 4,939.15 | 4,771.08 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 718,022 | 632,158 | 22,438.19 | 19,754.94 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 499,567 | 413,703 | 499,567 | 413,703 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 177,407 | 92,181 | 177,407 | 92,181 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,490 | 179,264 | 8,265.31 | 5,602 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,959 | 94,847 | 22,494.88 | 11,855.88 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 114,867 | 29,593 | 114,867 | 29,593 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 189,389 | 104,115 | 1,893.89 | 1,041.15 |
| map | retained | 100 | any_first | 1 / entries | 1 | 114,896 | 29,622 | 114,896 | 29,622 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 190,310 | 105,036 | 1,903.10 | 1,050.36 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,342,701 | 1,256,927 | 13,427.01 | 12,569.27 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 640,327 | 554,553 | 20,010.22 | 17,329.78 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 140,764 | 55,490 | 5,630.56 | 2,219.60 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 100,596 | 15,322 | 100,596 | 15,322 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 103,647 | 18,373 | 103,647 | 18,373 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,905,844 | 4,818,171 | 49,058.44 | 48,181.71 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,851,813 | 4,766,039 | 48,518.13 | 47,660.39 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 124,928 | 39,654 | 4,997.12 | 1,586.16 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 134,647 | 49,373 | 5,385.88 | 1,974.92 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 211,981 | 126,207 | 211,981 | 126,207 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 114,950 | 29,176 | 114,950 | 29,176 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,363,934 | 1,278,160 | 42,622.94 | 39,942.50 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,219 | 1,286,445 | 42,881.84 | 40,201.41 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,676,196 | 1,590,422 | 52,381.12 | 49,700.69 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,570,834 | 2,483,161 | 25,708.34 | 24,831.61 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,517,760 | 2,431,986 | 25,177.60 | 24,319.86 |
| map | retained | 100 | find_first | 1 / entries | 1 | 114,886 | 29,612 | 114,886 | 29,612 |
| map | retained | 100 | find_last | 100 / entries | 1 | 190,046 | 104,772 | 1,900.46 | 1,047.72 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 149,957 | 64,683 | 2,940.33 | 1,268.29 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 190,193 | 104,919 | 1,901.93 | 1,049.19 |
| map | retained | 100 | first | 1 / calls | 1 | 115,386 | 30,112 | 115,386 | 30,112 |
| map | retained | 100 | fold | 100 / entries | 1 | 198,217 | 112,943 | 1,982.17 | 1,129.43 |
| map | retained | 100 | for_each | 100 / entries | 1 | 190,377 | 105,103 | 1,903.77 | 1,051.03 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,739,849 | 4,652,189 | 47,398.49 | 46,521.89 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 333,805 | 248,531 | 10,431.41 | 7,766.59 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 101,055 | 15,781 | 101,055 | 15,781 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 100,915 | 15,641 | 100,915 | 15,641 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 103,589 | 18,315 | 103,589 | 18,315 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 103,712 | 18,438 | 103,712 | 18,438 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 207,603 | 121,829 | 207,603 | 121,829 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,143 | 125,369 | 211,143 | 125,369 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 134,814 | 49,540 | 5,392.56 | 1,981.60 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 192,135 | 106,861 | 1,921.35 | 1,068.61 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 134,886 | 49,612 | 4,215.19 | 1,550.38 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 140,675 | 55,401 | 4,396.09 | 1,731.28 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 201,828 | 116,554 | 2,018.28 | 1,165.54 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 144,857 | 59,583 | 4,526.78 | 1,861.97 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 159,382 | 74,108 | 1,593.82 | 741.08 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 122,989 | 37,715 | 3,843.41 | 1,178.59 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 131,368 | 46,094 | 5,254.72 | 1,843.76 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 126,013 | 40,739 | 5,040.52 | 1,629.56 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 167,256 | 81,982 | 1,672.56 | 819.82 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 131,223 | 45,949 | 4,100.72 | 1,435.91 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 125,957 | 40,683 | 5,038.28 | 1,627.32 |
| map | retained | 100 | last | 1 / calls | 1 | 117,727 | 32,453 | 117,727 | 32,453 |
| map | retained | 100 | len | 1 / calls | 1 | 95,441 | 10,551 | 95,441 | 10,551 |
| map | retained | 100 | new | 1 / calls | 1 | 243,922 | 156,660 | 243,922 | 156,660 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,574 | 131,800 | 217,574 | 131,800 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,468 | 124,694 | 210,468 | 124,694 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,734,333 | 4,648,887 | 47,343.33 | 46,488.87 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 206,913 | 121,139 | 206,913 | 121,139 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,453 | 124,679 | 210,453 | 124,679 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 145,753 | 60,479 | 5,830.12 | 2,419.16 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 139,668 | 54,394 | 5,586.72 | 2,175.76 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 131,620 | 46,346 | 5,264.80 | 1,853.84 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 125,783 | 40,509 | 5,031.32 | 1,620.36 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 144,551 | 59,277 | 5,782.04 | 2,371.08 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 138,709 | 53,435 | 5,548.36 | 2,137.40 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 290,777 | 205,003 | 290,777 | 205,003 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 114,937 | 29,163 | 114,937 | 29,163 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 211,934 | 126,160 | 211,934 | 126,160 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 114,895 | 29,121 | 114,895 | 29,121 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,171,664 | 4,085,890 | 41,716.64 | 40,858.90 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 962,687 | 876,913 | 30,083.97 | 27,403.53 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 128,324 | 43,050 | 4,010.12 | 1,345.31 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 140,451 | 55,177 | 4,389.09 | 1,724.28 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 127,838 | 42,564 | 3,994.94 | 1,330.12 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 127,828 | 42,554 | 3,994.62 | 1,329.81 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 139,553 | 54,279 | 4,361.03 | 1,696.22 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 139,420 | 54,146 | 4,356.88 | 1,692.06 |
| map | retained | 100 | storage | 1 / calls | 1 | 94,509 | 9,619 | 94,509 | 9,619 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 208,034 | 122,260 | 208,034 | 122,260 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,174 | 125,400 | 211,174 | 125,400 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,393 | 205,619 | 291,393 | 205,619 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 114,911 | 29,137 | 114,911 | 29,137 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 291,167 | 205,393 | 291,167 | 205,393 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 114,920 | 29,146 | 114,920 | 29,146 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,675,980 | 1,590,206 | 52,374.38 | 49,693.94 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 290,283 | 205,009 | 2,902.83 | 2,050.09 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 166,530 | 81,256 | 5,204.06 | 2,539.25 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 124,449 | 39,175 | 4,977.96 | 1,567 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 134,321 | 49,047 | 5,372.84 | 1,961.88 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 211,985 | 126,211 | 211,985 | 126,211 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,717 | 143,943 | 229,717 | 143,943 |
| map | retained | 100 | values_full | 100 / entries | 1 | 191,201 | 105,927 | 1,912.01 | 1,059.27 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 134,292 | 49,018 | 4,196.62 | 1,531.81 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 134,174 | 48,900 | 5,366.96 | 1,956 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 194,209 | 108,935 | 194,209 | 108,935 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,719,957 | 9,634,683 | 972.00 | 963.47 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 194,238 | 108,964 | 194,238 | 108,964 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,809,978 | 9,724,704 | 981.00 | 972.47 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 155,684,532 | 154,826,792 | 15,568.45 | 15,482.68 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 1,174,616 | 1,088,842 | 36,706.75 | 34,026.31 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 633,006 | 547,732 | 19,781.44 | 17,116.62 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 345,231 | 259,957 | 345,231 | 259,957 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 342,778 | 257,504 | 342,778 | 257,504 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 499,358,067 | 499,270,400 | 49,935.81 | 49,927.04 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 517,765,419 | 516,907,679 | 51,776.54 | 51,690.77 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 453,665 | 368,391 | 14,177.03 | 11,512.22 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 626,742 | 541,468 | 19,585.69 | 16,920.88 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 693,203 | 607,429 | 693,203 | 607,429 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 358,845 | 273,071 | 358,845 | 273,071 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 3,434,682 | 3,348,908 | 107,333.81 | 104,653.38 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,151,204 | 2,065,430 | 67,225.12 | 64,544.69 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 2,312,843 | 2,227,069 | 72,276.34 | 69,595.91 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 252,377,862 | 252,290,195 | 25,237.79 | 25,229.02 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 266,020,385 | 265,162,645 | 26,602.04 | 26,516.26 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 194,228 | 108,954 | 194,228 | 108,954 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,799,814 | 9,714,540 | 979.98 | 971.45 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,438,094 | 5,352,820 | 1,087.40 | 1,070.35 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,799,961 | 9,714,687 | 980.00 | 971.47 |
| map | retained | 10,000 | first | 1 / calls | 1 | 194,728 | 109,454 | 194,728 | 109,454 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,619,776 | 10,534,502 | 1,061.98 | 1,053.45 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,889,236 | 9,803,962 | 988.92 | 980.40 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 499,598,655 | 499,510,951 | 49,959.87 | 49,951.10 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,341,908 | 1,256,779 | 41,934.62 | 39,274.34 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 425,681 | 340,407 | 425,681 | 340,407 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 425,547 | 340,273 | 425,547 | 340,273 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 342,717 | 257,443 | 342,717 | 257,443 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 342,834 | 257,560 | 342,834 | 257,560 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 691,054 | 605,280 | 691,054 | 605,280 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 697,893 | 612,119 | 697,893 | 612,119 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,452 | 10,562 | 95,452 | 10,562 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 626,965 | 541,691 | 19,592.66 | 16,927.84 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,009,794 | 9,924,520 | 1,000.98 | 992.45 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 303,998 | 218,724 | 9,499.94 | 6,835.12 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 572,170 | 486,896 | 17,880.31 | 15,215.50 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,394,090 | 10,308,816 | 1,039.41 | 1,030.88 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 568,948 | 483,674 | 17,779.62 | 15,114.81 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,922,084 | 6,836,810 | 692.21 | 683.68 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 290,809 | 205,535 | 9,087.78 | 6,422.97 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 485,254 | 399,980 | 15,164.19 | 12,499.38 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 454,885 | 369,611 | 14,215.16 | 11,550.34 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,202,071 | 7,116,797 | 720.21 | 711.68 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 396,279 | 311,005 | 12,383.72 | 9,718.91 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 455,011 | 369,737 | 14,219.09 | 11,554.28 |
| map | retained | 10,000 | last | 1 / calls | 1 | 362,796 | 277,522 | 362,796 | 277,522 |
| map | retained | 10,000 | len | 1 / calls | 1 | 95,450 | 10,560 | 95,450 | 10,560 |
| map | retained | 10,000 | new | 1 / calls | 1 | 243,977 | 156,671 | 243,977 | 156,671 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 294,880 | 209,106 | 294,880 | 209,106 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 533,072 | 447,298 | 533,072 | 447,298 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 527,260,281 | 525,520,544 | 52,726.03 | 52,552.05 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 690,364 | 604,590 | 690,364 | 604,590 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 697,203 | 611,429 | 697,203 | 611,429 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 663,466 | 578,192 | 20,733.31 | 18,068.50 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 632,373 | 547,099 | 19,761.66 | 17,096.84 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 485,610 | 400,336 | 15,175.31 | 12,510.50 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 454,786 | 369,512 | 14,212.06 | 11,547.25 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 662,262 | 576,988 | 20,695.69 | 18,030.88 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 631,405 | 546,131 | 19,731.41 | 17,066.59 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 529,655 | 443,881 | 529,655 | 443,881 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 359,124 | 273,350 | 359,124 | 273,350 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 693,156 | 607,382 | 693,156 | 607,382 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 358,790 | 273,016 | 358,790 | 273,016 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 497,083,294 | 496,225,554 | 49,708.33 | 49,622.56 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 1,935,920 | 1,850,146 | 60,497.50 | 57,817.06 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 398,031 | 312,757 | 12,438.47 | 9,773.66 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 571,684 | 486,410 | 17,865.12 | 15,200.31 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 397,545 | 312,271 | 12,423.28 | 9,758.47 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 397,535 | 312,261 | 12,422.97 | 9,758.16 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 571,048 | 485,774 | 17,845.25 | 15,180.44 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 570,653 | 485,379 | 17,832.91 | 15,168.09 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 94,509 | 9,619 | 94,509 | 9,619 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 691,486 | 605,712 | 691,486 | 605,712 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 697,925 | 612,151 | 697,925 | 612,151 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 610,269 | 524,495 | 610,269 | 524,495 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 359,110 | 273,336 | 359,110 | 273,336 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 610,046 | 524,272 | 610,046 | 524,272 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 359,108 | 273,334 | 359,108 | 273,334 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,319,459 | 2,233,685 | 72,483.09 | 69,802.66 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,790,142 | 19,704,868 | 1,979.01 | 1,970.49 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 335,642 | 250,368 | 10,488.81 | 7,824 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 453,157 | 367,883 | 14,161.16 | 11,496.34 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 626,189 | 540,915 | 19,568.41 | 16,903.59 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 693,207 | 607,433 | 693,207 | 607,433 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 720,362 | 634,588 | 720,362 | 634,588 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,959,360 | 9,874,086 | 995.94 | 987.41 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 303,404 | 218,130 | 9,481.38 | 6,816.56 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 626,252 | 540,978 | 19,570.38 | 16,905.56 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 193,039 | 107,765 | 193,039 | 107,765 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,316,287 | 95,231,013 | 953.16 | 952.31 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 193,068 | 107,794 | 193,068 | 107,794 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,216,308 | 96,131,034 | 962.16 | 961.31 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,785,405,971 | 2,777,000,119 | 27,854.06 | 27,770.00 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 1,943,938 | 1,858,164 | 60,748.06 | 58,067.62 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 798,462 | 713,188 | 24,951.94 | 22,287.12 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 351,274 | 266,000 | 351,274 | 266,000 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 344,358 | 259,084 | 344,358 | 259,084 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,040,875,187 | 5,040,787,520 | 50,408.75 | 50,407.88 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,609,684,586 | 5,601,278,734 | 56,096.85 | 56,012.79 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 538,239 | 452,965 | 16,819.97 | 14,155.16 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 791,440 | 706,166 | 24,732.50 | 22,067.69 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,283 | 622,509 | 708,283 | 622,509 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 355,848 | 270,074 | 355,848 | 270,074 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,182 | 8,977,408 | 283,224.44 | 280,544 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,511 | 2,214,737 | 71,890.97 | 69,210.53 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,950,273 | 2,864,499 | 92,196.03 | 89,515.59 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,560,817,197 | 2,560,729,530 | 25,608.17 | 25,607.30 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,089,843,990 | 3,081,438,138 | 30,898.44 | 30,814.38 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 193,058 | 107,784 | 193,058 | 107,784 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,116,144 | 96,030,870 | 961.16 | 960.31 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,517,552 | 52,432,278 | 1,050.33 | 1,048.62 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,116,291 | 96,031,017 | 961.16 | 960.31 |
| map | retained | 100,000 | first | 1 / calls | 1 | 193,558 | 108,284 | 193,558 | 108,284 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,316,106 | 104,230,832 | 1,043.16 | 1,042.31 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,015,566 | 96,930,292 | 970.16 | 969.30 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,041,839,990 | 5,041,752,286 | 50,418.40 | 50,417.52 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,539,128 | 4,453,999 | 141,847.75 | 139,187.47 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 431,724 | 346,450 | 431,724 | 346,450 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 431,590 | 346,316 | 431,590 | 346,316 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 344,297 | 259,023 | 344,297 | 259,023 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 344,414 | 259,140 | 344,414 | 259,140 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 706,902 | 621,128 | 706,902 | 621,128 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 692,456 | 606,682 | 692,456 | 606,682 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,452 | 10,562 | 95,452 | 10,562 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 791,663 | 706,389 | 24,739.47 | 22,074.66 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,216,124 | 98,130,850 | 982.16 | 981.31 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 373,827 | 288,553 | 11,682.09 | 9,017.28 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,634 | 579,360 | 20,769.81 | 18,105 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,898,314 | 101,813,040 | 1,018.98 | 1,018.13 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 587,882 | 502,608 | 18,371.31 | 15,706.50 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,422,046 | 67,336,772 | 674.22 | 673.37 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 282,289 | 197,015 | 8,821.53 | 6,156.72 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 578,684 | 493,410 | 18,083.88 | 15,419.06 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 539,389 | 454,115 | 16,855.91 | 14,191.09 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,017,194 | 69,931,920 | 700.17 | 699.32 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,469 | 409,195 | 15,452.16 | 12,787.34 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 539,585 | 454,311 | 16,862.03 | 14,197.22 |
| map | retained | 100,000 | last | 1 / calls | 1 | 366,337 | 281,063 | 366,337 | 281,063 |
| map | retained | 100,000 | len | 1 / calls | 1 | 95,450 | 10,560 | 95,450 | 10,560 |
| map | retained | 100,000 | new | 1 / calls | 1 | 243,977 | 156,671 | 243,977 | 156,671 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 290,968 | 205,194 | 290,968 | 205,194 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,696 | 450,922 | 536,696 | 450,922 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,908,406,145 | 6,891,349,037 | 69,084.06 | 68,913.49 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 706,212 | 620,438 | 706,212 | 620,438 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,766 | 605,992 | 691,766 | 605,992 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 836,896 | 751,622 | 26,153 | 23,488.19 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 796,947 | 711,673 | 24,904.59 | 22,239.78 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 579,990 | 494,716 | 18,124.69 | 15,459.88 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 539,290 | 454,016 | 16,852.81 | 14,188 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 836,623 | 751,349 | 26,144.47 | 23,479.66 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 795,889 | 710,615 | 24,871.53 | 22,206.72 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 545,119 | 459,345 | 545,119 | 459,345 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 356,127 | 270,353 | 356,127 | 270,353 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 708,236 | 622,462 | 708,236 | 622,462 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 355,793 | 270,019 | 355,793 | 270,019 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,881,410,609 | 5,873,004,757 | 58,814.11 | 58,730.05 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,025,644 | 1,939,870 | 63,301.38 | 60,620.94 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 492,169 | 406,895 | 15,380.28 | 12,715.47 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 665,124 | 579,850 | 20,785.12 | 18,120.31 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,683 | 406,409 | 15,365.09 | 12,700.28 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,673 | 406,399 | 15,364.78 | 12,699.97 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,512 | 578,238 | 20,734.75 | 18,069.94 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 664,093 | 578,819 | 20,752.91 | 18,088.09 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 94,509 | 9,619 | 94,509 | 9,619 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 707,334 | 621,560 | 707,334 | 621,560 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 692,488 | 606,714 | 692,488 | 606,714 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 625,792 | 540,018 | 625,792 | 540,018 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,600 | 270,826 | 356,600 | 270,826 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,510 | 539,736 | 625,510 | 539,736 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 356,111 | 270,337 | 356,111 | 270,337 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,956,908 | 2,871,134 | 92,403.38 | 89,722.94 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,016,472 | 195,931,198 | 1,960.16 | 1,959.31 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 405,471 | 320,197 | 12,670.97 | 10,006.16 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 537,731 | 452,457 | 16,804.09 | 14,139.28 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 791,117 | 705,843 | 24,722.41 | 22,057.59 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 708,287 | 622,513 | 708,287 | 622,513 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 711,928 | 626,154 | 711,928 | 626,154 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,715,690 | 97,630,416 | 977.16 | 976.30 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 373,233 | 287,959 | 11,663.53 | 8,998.72 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 790,950 | 705,676 | 24,717.19 | 22,052.38 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 204,490 | 118,877 | 204,490 | 118,877 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 281,792 | 196,179 | 2,817.92 | 1,961.79 |
| map | stable | 100 | any_first | 1 / entries | 1 | 204,519 | 118,906 | 204,519 | 118,906 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 282,713 | 197,100 | 2,827.13 | 1,971 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 1,450,519 | 1,364,406 | 14,505.19 | 13,644.06 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 829,979 | 743,866 | 25,936.84 | 23,245.81 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 231,082 | 145,469 | 9,243.28 | 5,818.76 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 190,307 | 104,694 | 190,307 | 104,694 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 193,358 | 107,745 | 193,358 | 107,745 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,179,025 | 5,091,013 | 51,790.25 | 50,910.13 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,129,079 | 5,042,966 | 51,290.79 | 50,429.66 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 215,422 | 129,809 | 8,616.88 | 5,192.36 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 224,965 | 139,352 | 8,998.60 | 5,574.08 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,765 | 295,652 | 381,765 | 295,652 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,817 | 118,704 | 204,817 | 118,704 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,658,297 | 1,572,184 | 51,821.78 | 49,130.75 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,666,582 | 1,580,469 | 52,080.69 | 49,389.66 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 1,968,244 | 1,882,131 | 61,507.62 | 58,816.59 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,644,998 | 2,556,986 | 26,449.98 | 25,569.86 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,594,103 | 2,507,990 | 25,941.03 | 25,079.90 |
| map | stable | 100 | find_first | 1 / entries | 1 | 204,509 | 118,896 | 204,509 | 118,896 |
| map | stable | 100 | find_last | 100 / entries | 1 | 282,449 | 196,836 | 2,824.49 | 1,968.36 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 240,970 | 155,357 | 4,724.90 | 3,046.22 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 282,596 | 196,983 | 2,825.96 | 1,969.83 |
| map | stable | 100 | first | 1 / calls | 1 | 205,009 | 119,396 | 205,009 | 119,396 |
| map | stable | 100 | fold | 100 / entries | 1 | 290,620 | 205,007 | 2,906.20 | 2,050.07 |
| map | stable | 100 | for_each | 100 / entries | 1 | 282,780 | 197,167 | 2,827.80 | 1,971.67 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 4,985,470 | 4,897,458 | 49,854.70 | 48,974.58 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 558,004 | 472,391 | 17,437.62 | 14,762.22 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 190,869 | 105,256 | 190,869 | 105,256 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 190,729 | 105,116 | 190,729 | 105,116 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 193,300 | 107,687 | 193,300 | 107,687 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 193,423 | 107,810 | 193,423 | 107,810 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 377,284 | 291,171 | 377,284 | 291,171 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 380,824 | 294,711 | 380,824 | 294,711 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 96,315 | 11,203 | 96,315 | 11,203 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 225,132 | 139,519 | 9,005.28 | 5,580.76 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 284,538 | 198,925 | 2,845.38 | 1,989.25 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 225,204 | 139,591 | 7,037.62 | 4,362.22 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 230,993 | 145,380 | 7,218.53 | 4,543.12 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 294,231 | 208,618 | 2,942.31 | 2,086.18 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 235,175 | 149,562 | 7,349.22 | 4,673.81 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 252,225 | 166,612 | 2,522.25 | 1,666.12 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 213,483 | 127,870 | 6,671.34 | 3,995.94 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 221,862 | 136,249 | 8,874.48 | 5,449.96 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 216,507 | 130,894 | 8,660.28 | 5,235.76 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 260,099 | 174,486 | 2,600.99 | 1,744.86 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 221,717 | 136,104 | 6,928.66 | 4,253.25 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 216,451 | 130,838 | 8,658.04 | 5,233.52 |
| map | stable | 100 | last | 1 / calls | 1 | 207,541 | 121,928 | 207,541 | 121,928 |
| map | stable | 100 | len | 1 / calls | 1 | 96,313 | 11,201 | 96,313 | 11,201 |
| map | stable | 100 | new | 1 / calls | 1 | 400,393 | 312,782 | 400,393 | 312,782 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,451 | 301,338 | 387,451 | 301,338 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,345 | 294,232 | 380,345 | 294,232 |
| map | stable | 100 | populate | 100 / entry | 1 | 4,981,702 | 4,895,798 | 49,817.02 | 48,957.98 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 376,594 | 290,481 | 376,594 | 290,481 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 380,134 | 294,021 | 380,134 | 294,021 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 238,822 | 153,209 | 9,552.88 | 6,128.36 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 232,737 | 147,124 | 9,309.48 | 5,884.96 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 222,114 | 136,501 | 8,884.56 | 5,460.04 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 216,277 | 130,664 | 8,651.08 | 5,226.56 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 237,620 | 152,007 | 9,504.80 | 6,080.28 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 231,778 | 146,165 | 9,271.12 | 5,846.60 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 464,818 | 378,705 | 464,818 | 378,705 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 204,804 | 118,691 | 204,804 | 118,691 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,718 | 295,605 | 381,718 | 295,605 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 204,762 | 118,649 | 204,762 | 118,649 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,660,541 | 4,574,428 | 46,605.41 | 45,744.28 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,201,380 | 1,115,267 | 37,543.12 | 34,852.09 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 218,818 | 133,205 | 6,838.06 | 4,162.66 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 230,769 | 145,156 | 7,211.53 | 4,536.12 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 218,332 | 132,719 | 6,822.88 | 4,147.47 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 218,322 | 132,709 | 6,822.56 | 4,147.16 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 229,871 | 144,258 | 7,183.47 | 4,508.06 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 229,738 | 144,125 | 7,179.31 | 4,503.91 |
| map | stable | 100 | storage | 1 / calls | 1 | 95,495 | 10,269 | 95,495 | 10,269 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 377,818 | 291,705 | 377,818 | 291,705 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 380,855 | 294,742 | 380,855 | 294,742 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 465,537 | 379,424 | 465,537 | 379,424 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 204,778 | 118,665 | 204,778 | 118,665 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 465,311 | 379,198 | 465,311 | 379,198 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 204,787 | 118,674 | 204,787 | 118,674 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 1,968,028 | 1,881,915 | 61,500.88 | 58,809.84 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 382,686 | 297,073 | 3,826.86 | 2,970.73 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 256,848 | 171,235 | 8,026.50 | 5,351.09 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 214,943 | 129,330 | 8,597.72 | 5,173.20 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 224,639 | 139,026 | 8,985.56 | 5,561.04 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,769 | 295,656 | 381,769 | 295,656 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 403,606 | 317,493 | 403,606 | 317,493 |
| map | stable | 100 | values_full | 100 / entries | 1 | 283,604 | 197,991 | 2,836.04 | 1,979.91 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 224,610 | 138,997 | 7,019.06 | 4,343.66 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 224,492 | 138,879 | 8,979.68 | 5,555.16 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 207,315 | 121,702 | 207,315 | 121,702 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,129,983 | 10,044,370 | 1,013.00 | 1,004.44 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 207,344 | 121,731 | 207,344 | 121,731 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,220,004 | 10,134,391 | 1,022.00 | 1,013.44 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 166,154,457 | 165,293,327 | 16,615.45 | 16,529.33 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 1,369,847 | 1,283,734 | 42,807.72 | 40,116.69 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 247,502 | 161,889 | 7,734.44 | 5,059.03 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 198,429 | 112,816 | 198,429 | 112,816 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 195,976 | 110,363 | 195,976 | 110,363 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 566,524,944 | 566,436,916 | 56,652.49 | 56,643.69 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 584,977,307 | 584,116,177 | 58,497.73 | 58,411.62 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 228,425 | 142,812 | 7,138.28 | 4,462.88 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 241,238 | 155,625 | 7,538.69 | 4,863.28 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 626,470 | 540,357 | 626,470 | 540,357 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 212,195 | 126,082 | 212,195 | 126,082 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 3,840,629 | 3,754,516 | 120,019.66 | 117,328.62 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,477,151 | 2,391,038 | 77,410.97 | 74,719.94 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 2,716,011 | 2,629,898 | 84,875.34 | 82,184.31 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 282,516,771 | 282,428,743 | 28,251.68 | 28,242.87 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 295,085,115 | 294,223,985 | 29,508.51 | 29,422.40 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 207,334 | 121,721 | 207,334 | 121,721 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,209,840 | 10,124,227 | 1,020.98 | 1,012.42 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,688,270 | 5,602,657 | 1,137.43 | 1,120.31 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,209,987 | 10,124,374 | 1,021.00 | 1,012.44 |
| map | stable | 10,000 | first | 1 / calls | 1 | 207,834 | 122,221 | 207,834 | 122,221 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,029,802 | 10,944,189 | 1,102.98 | 1,094.42 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,299,262 | 10,213,649 | 1,029.93 | 1,021.36 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 566,452,572 | 566,364,518 | 56,645.26 | 56,636.45 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,517,713 | 1,432,223 | 47,428.53 | 44,756.97 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 198,978 | 113,365 | 198,978 | 113,365 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 198,848 | 113,235 | 198,848 | 113,235 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 195,915 | 110,302 | 195,915 | 110,302 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 196,028 | 110,415 | 196,028 | 110,415 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 624,203 | 538,090 | 624,203 | 538,090 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 631,042 | 544,929 | 631,042 | 544,929 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,434 | 11,221 | 96,434 | 11,221 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 241,461 | 155,848 | 7,545.66 | 4,870.25 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,419,820 | 10,334,207 | 1,041.98 | 1,033.42 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 237,799 | 152,186 | 7,431.22 | 4,755.81 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 265,971 | 180,358 | 8,311.59 | 5,636.19 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,821,551 | 10,735,938 | 1,082.16 | 1,073.59 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 262,749 | 177,136 | 8,210.91 | 5,535.50 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,372,326 | 7,286,713 | 737.23 | 728.67 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 224,786 | 139,173 | 7,024.56 | 4,349.16 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 260,018 | 174,297 | 8,125.56 | 5,446.78 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 229,649 | 144,036 | 7,176.53 | 4,501.12 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,669,748 | 7,584,135 | 766.97 | 758.41 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 250,256 | 164,643 | 7,820.50 | 5,145.09 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 229,771 | 144,158 | 7,180.34 | 4,504.94 |
| map | stable | 10,000 | last | 1 / calls | 1 | 216,093 | 130,480 | 216,093 | 130,480 |
| map | stable | 10,000 | len | 1 / calls | 1 | 96,432 | 11,219 | 96,432 | 11,219 |
| map | stable | 10,000 | new | 1 / calls | 1 | 400,440 | 312,811 | 400,440 | 312,811 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 388,240 | 302,127 | 388,240 | 302,127 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 466,432 | 380,319 | 466,432 | 380,319 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 565,660,260 | 563,913,518 | 56,566.03 | 56,391.35 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 623,513 | 537,400 | 623,513 | 537,400 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 630,352 | 544,239 | 630,352 | 544,239 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 441,526 | 355,805 | 13,797.69 | 11,118.91 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 410,425 | 324,812 | 12,825.78 | 10,150.38 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 260,374 | 174,653 | 8,136.69 | 5,457.91 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 229,550 | 143,937 | 7,173.44 | 4,498.03 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 440,322 | 354,601 | 13,760.06 | 11,081.28 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 409,465 | 323,852 | 12,795.78 | 10,120.38 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 462,912 | 376,799 | 462,912 | 376,799 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 212,474 | 126,361 | 212,474 | 126,361 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 626,423 | 540,310 | 626,423 | 540,310 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 212,140 | 126,027 | 212,140 | 126,027 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 551,955,602 | 551,094,472 | 55,195.56 | 55,109.45 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 2,278,193 | 2,192,080 | 71,193.53 | 68,502.50 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 252,012 | 166,399 | 7,875.38 | 5,199.97 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 265,489 | 179,876 | 8,296.53 | 5,621.12 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 251,526 | 165,913 | 7,860.19 | 5,184.78 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 251,516 | 165,903 | 7,859.88 | 5,184.47 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 264,849 | 179,236 | 8,276.53 | 5,601.12 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 264,458 | 178,845 | 8,264.31 | 5,588.91 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 95,491 | 10,278 | 95,491 | 10,278 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 624,738 | 538,625 | 624,738 | 538,625 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 631,074 | 544,961 | 631,074 | 544,961 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 463,633 | 377,520 | 463,633 | 377,520 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 212,464 | 126,351 | 212,464 | 126,351 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 463,406 | 377,293 | 463,406 | 377,293 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 212,458 | 126,345 | 212,458 | 126,345 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,722,387 | 2,636,274 | 85,074.59 | 82,383.56 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,200,168 | 20,114,555 | 2,020.02 | 2,011.46 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 269,443 | 183,830 | 8,420.09 | 5,744.69 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 227,917 | 142,304 | 7,122.41 | 4,447 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 240,685 | 155,072 | 7,521.41 | 4,846 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 626,474 | 540,361 | 626,474 | 540,361 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 821,221 | 735,108 | 821,221 | 735,108 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,369,386 | 10,283,773 | 1,036.94 | 1,028.38 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 237,205 | 151,592 | 7,412.66 | 4,737.25 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 240,748 | 155,135 | 7,523.38 | 4,847.97 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 206,145 | 120,532 | 206,145 | 120,532 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,521,603 | 98,435,990 | 985.22 | 984.36 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 206,174 | 120,561 | 206,174 | 120,561 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,421,624 | 99,336,011 | 994.22 | 993.36 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 2,902,119,641 | 2,893,680,567 | 29,021.20 | 28,936.81 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 2,153,541 | 2,067,428 | 67,298.16 | 64,607.12 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 252,958 | 167,345 | 7,904.94 | 5,229.53 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 204,472 | 118,859 | 204,472 | 118,859 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 197,556 | 111,943 | 197,556 | 111,943 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 5,776,866,114 | 5,776,778,086 | 57,768.66 | 57,767.78 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,921,447,043 | 5,913,007,969 | 59,214.47 | 59,130.08 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 232,999 | 147,386 | 7,281.22 | 4,605.81 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 245,936 | 160,323 | 7,685.50 | 5,010.09 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,550 | 555,437 | 641,550 | 555,437 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,198 | 123,085 | 209,198 | 123,085 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,669,129 | 8,583,016 | 270,910.28 | 268,219.25 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,626,458 | 2,540,345 | 82,076.81 | 79,385.78 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,355,693 | 3,269,580 | 104,865.41 | 102,174.38 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,926,792,373 | 2,926,704,345 | 29,267.92 | 29,267.04 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,019,838,634 | 3,011,399,560 | 30,198.39 | 30,114.00 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 206,164 | 120,551 | 206,164 | 120,551 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,321,460 | 99,235,847 | 993.21 | 992.36 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,168,153 | 54,082,540 | 1,083.34 | 1,081.63 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,321,607 | 99,235,994 | 993.22 | 992.36 |
| map | stable | 100,000 | first | 1 / calls | 1 | 206,664 | 121,051 | 206,664 | 121,051 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,521,422 | 107,435,809 | 1,075.21 | 1,074.36 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,220,882 | 100,135,269 | 1,002.21 | 1,001.35 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 5,774,723,787 | 5,774,635,733 | 57,747.24 | 57,746.36 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,514,933 | 1,429,443 | 47,341.66 | 44,670.09 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 205,021 | 119,408 | 205,021 | 119,408 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 204,891 | 119,278 | 204,891 | 119,278 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 197,495 | 111,882 | 197,495 | 111,882 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 197,608 | 111,995 | 197,608 | 111,995 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 640,051 | 553,938 | 640,051 | 553,938 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 625,605 | 539,492 | 625,605 | 539,492 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,434 | 11,221 | 96,434 | 11,221 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 246,159 | 160,546 | 7,692.47 | 5,017.06 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,421,440 | 101,335,827 | 1,014.21 | 1,013.36 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 227,628 | 142,015 | 7,113.38 | 4,437.97 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 280,031 | 194,418 | 8,750.97 | 6,075.56 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,276,085 | 105,190,472 | 1,052.76 | 1,051.90 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 283,275 | 197,662 | 8,852.34 | 6,176.94 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,021,514 | 70,935,901 | 710.22 | 709.36 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 216,266 | 130,653 | 6,758.31 | 4,082.91 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 271,911 | 186,298 | 8,497.22 | 5,821.81 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 234,153 | 148,540 | 7,317.28 | 4,641.88 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,789,117 | 73,703,504 | 737.89 | 737.04 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 270,038 | 184,425 | 8,438.69 | 5,763.28 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 234,345 | 148,732 | 7,323.28 | 4,647.88 |
| map | stable | 100,000 | last | 1 / calls | 1 | 219,346 | 133,739 | 219,346 | 133,739 |
| map | stable | 100,000 | len | 1 / calls | 1 | 96,432 | 11,219 | 96,432 | 11,219 |
| map | stable | 100,000 | new | 1 / calls | 1 | 400,440 | 312,811 | 400,440 | 312,811 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,328 | 298,215 | 384,328 | 298,215 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,056 | 383,943 | 470,056 | 383,943 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,364,741,234 | 7,347,614,289 | 73,647.41 | 73,476.14 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 639,361 | 553,248 | 639,361 | 553,248 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 624,915 | 538,802 | 624,915 | 538,802 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 533,419 | 447,806 | 16,669.34 | 13,993.94 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 494,999 | 409,386 | 15,468.72 | 12,793.31 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 272,937 | 187,324 | 8,529.28 | 5,853.88 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 234,054 | 148,441 | 7,314.19 | 4,638.78 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 532,007 | 446,394 | 16,625.22 | 13,949.81 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 493,949 | 408,336 | 15,435.91 | 12,760.50 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 478,376 | 392,263 | 478,376 | 392,263 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 209,477 | 123,364 | 209,477 | 123,364 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 641,503 | 555,390 | 641,503 | 555,390 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 209,143 | 123,030 | 209,143 | 123,030 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,431,985,166 | 6,423,546,092 | 64,319.85 | 64,235.46 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,332,332 | 2,246,219 | 72,885.38 | 70,194.34 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 267,750 | 182,137 | 8,367.19 | 5,691.78 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 280,529 | 194,916 | 8,766.53 | 6,091.12 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 267,264 | 181,651 | 8,352 | 5,676.59 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 267,254 | 181,641 | 8,351.69 | 5,676.28 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 278,909 | 193,296 | 8,715.91 | 6,040.50 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 279,498 | 193,885 | 8,734.31 | 6,058.91 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 95,491 | 10,278 | 95,491 | 10,278 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 640,586 | 554,473 | 640,586 | 554,473 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 625,637 | 539,524 | 625,637 | 539,524 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 479,156 | 393,043 | 479,156 | 393,043 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 209,954 | 123,841 | 209,954 | 123,841 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 478,870 | 392,757 | 478,870 | 392,757 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 209,461 | 123,348 | 209,461 | 123,348 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,362,088 | 3,275,975 | 105,065.25 | 102,374.22 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,221,788 | 199,136,175 | 1,992.22 | 1,991.36 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 259,272 | 173,659 | 8,102.25 | 5,426.84 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 232,491 | 146,878 | 7,265.34 | 4,589.94 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 245,613 | 160,000 | 7,675.41 | 5,000 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 641,554 | 555,441 | 641,554 | 555,441 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 812,787 | 726,674 | 812,787 | 726,674 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,921,006 | 100,835,393 | 1,009.21 | 1,008.35 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 227,034 | 141,421 | 7,094.81 | 4,419.41 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 245,446 | 159,833 | 7,670.19 | 4,994.78 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 316,065 | 230,835 | 9,877.03 | 7,213.59 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 106,662 | 21,388 | 106,662 | 21,388 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 100,891 | 15,762 | 100,891 | 15,762 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,439,670 | 1,353,857 | 44,989.69 | 42,308.03 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 211,953 | 126,241 | 211,953 | 126,241 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 331,382 | 246,152 | 10,355.69 | 7,692.25 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 106,767 | 21,493 | 106,767 | 21,493 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 101,399 | 16,270 | 101,399 | 16,270 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 240,248 | 155,119 | 2,402.48 | 1,551.19 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 238,851 | 153,722 | 2,388.51 | 1,537.22 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,790,209 | 1,703,900 | 55,944.03 | 53,246.88 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 221,962 | 135,887 | 221,962 | 135,887 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,360 | 10,470 | 95,360 | 10,470 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,498 | 27,369 | 112,498 | 27,369 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,830 | 59,701 | 4,525.94 | 1,865.66 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,733 | 103,604 | 1,887.33 | 1,036.04 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 240,309 | 155,180 | 2,403.09 | 1,551.80 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,380 | 102,251 | 1,873.80 | 1,022.51 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,825 | 153,696 | 2,388.25 | 1,536.96 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,369 | 10,479 | 95,369 | 10,479 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,036,434 | 4,950,573 | 50,364.34 | 49,505.73 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,530,400 | 2,444,587 | 79,075 | 76,393.34 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,281 | 40,424 | 126,281 | 40,424 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 326,189 | 240,477 | 326,189 | 240,477 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 111,589 | 26,460 | 111,589 | 26,460 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 245,370 | 159,976 | 245,370 | 159,976 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 235,242 | 149,848 | 235,242 | 149,848 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 218,298 | 133,169 | 2,182.98 | 1,331.69 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 260,039 | 174,910 | 2,600.39 | 1,749.10 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 233,131 | 147,737 | 233,131 | 147,737 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 91,296 | 6,406 | 91,296 | 6,406 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,703,383 | 1,617,882 | 53,230.72 | 50,558.81 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 350,413 | 264,916 | 350,413 | 264,916 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 264,846 | 179,362 | 264,846 | 179,362 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 4,241,095 | 4,155,015 | 132,534.22 | 129,844.22 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 618,287 | 532,207 | 618,287 | 532,207 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,718,700 | 1,633,199 | 53,709.38 | 51,037.47 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 350,509 | 265,012 | 350,509 | 265,012 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 345,336 | 259,852 | 345,336 | 259,852 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,199,454 | 15,113,970 | 1,519.95 | 1,511.40 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,099,172 | 15,013,688 | 1,509.92 | 1,501.37 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 2,522,907 | 2,436,826 | 78,840.84 | 76,150.81 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 864,059 | 777,606 | 864,059 | 777,606 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 95,852 | 10,721 | 95,852 | 10,721 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 360,106 | 274,622 | 360,106 | 274,622 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 381,835 | 296,351 | 11,932.34 | 9,260.97 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,952,056 | 9,866,572 | 995.21 | 986.66 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,199,515 | 15,114,031 | 1,519.95 | 1,511.40 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,851,812 | 9,766,328 | 985.18 | 976.63 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,099,146 | 15,013,662 | 1,509.91 | 1,501.37 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 95,861 | 10,730 | 95,861 | 10,730 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 539,606,837 | 537,888,972 | 53,960.68 | 53,788.90 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,262,918 | 8,176,838 | 258,216.19 | 255,526.19 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 368,554 | 282,474 | 368,554 | 282,474 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,091,317 | 1,005,237 | 1,091,317 | 1,005,237 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 359,154 | 273,670 | 359,154 | 273,670 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 580,731 | 495,337 | 580,731 | 495,337 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 493,541 | 408,171 | 493,541 | 408,171 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,619,186 | 13,533,702 | 1,361.92 | 1,353.37 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,705,691 | 17,620,207 | 1,770.57 | 1,762.02 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 309,810 | 224,427 | 309,810 | 224,427 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 91,788 | 6,657 | 91,788 | 6,657 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,509,120 | 4,423,622 | 140,910 | 138,238.19 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 267,797 | 182,281 | 267,797 | 182,281 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 342,126 | 256,639 | 342,126 | 256,639 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,326,128 | 12,240,044 | 385,191.50 | 382,501.38 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 695,607 | 609,537 | 695,607 | 609,537 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,524,437 | 6,438,939 | 203,888.66 | 201,216.84 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 267,902 | 182,386 | 267,902 | 182,386 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 422,625 | 337,138 | 422,625 | 337,138 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,773,983 | 149,688,496 | 1,497.74 | 1,496.88 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,773,824 | 148,688,337 | 1,487.74 | 1,486.88 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,535,984 | 2,449,903 | 79,249.50 | 76,559.47 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 854,497 | 768,064 | 854,497 | 768,064 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,836 | 10,702 | 95,836 | 10,702 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 280,123 | 194,636 | 280,123 | 194,636 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,789 | 376,302 | 14,430.91 | 11,759.44 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,293,460 | 97,207,973 | 972.93 | 972.08 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,774,044 | 149,688,557 | 1,497.74 | 1,496.89 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,293,779 | 96,208,292 | 962.94 | 962.08 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,773,798 | 148,688,311 | 1,487.74 | 1,486.88 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,845 | 10,711 | 95,845 | 10,711 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,524,554,481 | 5,507,729,909 | 55,245.54 | 55,077.30 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,569,685 | 24,483,601 | 767,802.66 | 765,112.53 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,723 | 202,624 | 288,723 | 202,624 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,739,118 | 1,653,048 | 1,739,118 | 1,653,048 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 279,282 | 193,795 | 279,282 | 193,795 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 498,060 | 412,666 | 498,060 | 412,666 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 574,130 | 488,785 | 574,130 | 488,785 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,716,281 | 134,630,794 | 1,347.16 | 1,346.31 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,448,952 | 175,363,465 | 1,754.49 | 1,753.63 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 324,586 | 239,241 | 324,586 | 239,241 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 91,772 | 6,638 | 91,772 | 6,638 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 536,969 | 451,366 | 16,780.28 | 14,105.19 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 196,123 | 110,510 | 196,123 | 110,510 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 190,879 | 105,276 | 190,879 | 105,276 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,867,536 | 1,781,350 | 58,360.50 | 55,667.19 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 385,942 | 299,756 | 385,942 | 299,756 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 555,582 | 469,979 | 17,361.94 | 14,686.84 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 196,237 | 110,624 | 196,237 | 110,624 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 191,238 | 105,635 | 191,238 | 105,635 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 334,285 | 248,682 | 3,342.85 | 2,486.82 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 332,883 | 247,280 | 3,328.83 | 2,472.80 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,067,989 | 1,981,547 | 64,624.66 | 61,923.34 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,413 | 305,108 | 391,413 | 305,108 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,221 | 11,100 | 96,221 | 11,100 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 202,468 | 116,865 | 202,468 | 116,865 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 234,883 | 149,280 | 7,340.09 | 4,665 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,570 | 196,967 | 2,825.70 | 1,969.67 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,346 | 248,743 | 3,343.46 | 2,487.43 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 281,206 | 195,603 | 2,812.06 | 1,956.03 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 332,857 | 247,254 | 3,328.57 | 2,472.54 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,230 | 11,109 | 96,230 | 11,109 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,249,499 | 5,163,311 | 52,494.99 | 51,633.11 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,864,824 | 2,778,638 | 89,525.75 | 86,832.44 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 215,907 | 129,711 | 215,907 | 129,711 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 500,517 | 414,331 | 500,517 | 414,331 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 201,282 | 115,679 | 201,282 | 115,679 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 354,004 | 268,260 | 354,004 | 268,260 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 332,907 | 247,163 | 332,907 | 247,163 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 322,070 | 236,467 | 3,220.70 | 2,364.67 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 376,800 | 291,197 | 3,768 | 2,911.97 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 323,211 | 237,467 | 323,211 | 237,467 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 92,037 | 6,916 | 92,037 | 6,916 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,315,902 | 1,230,282 | 41,121.94 | 38,446.31 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 203,413 | 117,807 | 203,413 | 117,807 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 198,020 | 112,291 | 198,020 | 112,291 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 4,889,702 | 4,803,510 | 152,803.19 | 150,109.69 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 719,259 | 632,947 | 719,259 | 632,947 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,334,515 | 1,248,895 | 41,703.59 | 39,027.97 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 203,518 | 117,912 | 203,518 | 117,912 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 198,622 | 112,893 | 198,622 | 112,893 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,780,237 | 15,694,508 | 1,578.02 | 1,569.45 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,679,844 | 15,594,115 | 1,567.98 | 1,559.41 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 2,911,060 | 2,824,619 | 90,970.62 | 88,269.34 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 949,954 | 863,295 | 949,954 | 863,295 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 96,802 | 11,323 | 96,802 | 11,323 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 213,294 | 127,565 | 213,294 | 127,565 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 396,770 | 311,041 | 12,399.06 | 9,720.03 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,478,374 | 10,392,645 | 1,047.84 | 1,039.26 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,780,298 | 15,694,569 | 1,578.03 | 1,569.46 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,378,019 | 10,292,290 | 1,037.80 | 1,029.23 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,679,818 | 15,594,089 | 1,567.98 | 1,559.41 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 96,811 | 11,332 | 96,811 | 11,332 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 610,665,937 | 608,943,923 | 61,066.59 | 60,894.39 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,110,417 | 9,024,214 | 284,700.53 | 282,006.69 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 222,652 | 136,238 | 222,652 | 136,238 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,199,420 | 1,113,108 | 1,199,420 | 1,113,108 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 212,350 | 126,621 | 212,350 | 126,621 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 513,111 | 427,626 | 513,111 | 427,626 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 511,411 | 425,796 | 511,411 | 425,796 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 15,531,826 | 15,446,097 | 1,553.18 | 1,544.61 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 21,736,761 | 21,651,032 | 2,173.68 | 2,165.10 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 342,161 | 256,546 | 342,161 | 256,546 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 92,738 | 7,259 | 92,738 | 7,259 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 761,632 | 675,906 | 23,801 | 21,122.06 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 200,977 | 115,140 | 200,977 | 115,140 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 195,387 | 109,543 | 195,387 | 109,543 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 12,899,722 | 12,813,400 | 403,116.31 | 400,418.75 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 796,347 | 709,907 | 796,347 | 709,907 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 780,245 | 694,519 | 24,382.66 | 21,703.72 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 201,082 | 115,245 | 201,082 | 115,245 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 196,100 | 110,256 | 196,100 | 110,256 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,759,765 | 154,673,908 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,759,385 | 153,673,528 | 1,537.59 | 1,536.74 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 2,858,958 | 2,772,645 | 89,342.44 | 86,645.16 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 945,076 | 858,283 | 945,076 | 858,283 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,920 | 11,453 | 96,920 | 11,453 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 213,371 | 127,527 | 213,371 | 127,527 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 396,586 | 310,742 | 12,393.31 | 9,710.69 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,777 | 101,643,920 | 1,017.30 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,826 | 154,673,969 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,729,439 | 100,643,582 | 1,007.29 | 1,006.44 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,359 | 153,673,502 | 1,537.59 | 1,536.74 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,929 | 11,462 | 96,929 | 11,462 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,272,815,173 | 6,255,935,359 | 62,728.15 | 62,559.35 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,349,055 | 23,262,733 | 729,657.97 | 726,960.41 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 222,548 | 136,135 | 222,548 | 136,135 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,852,022 | 1,765,582 | 1,852,022 | 1,765,582 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 212,536 | 126,692 | 212,536 | 126,692 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 519,242 | 433,633 | 519,242 | 433,633 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 508,908 | 423,165 | 508,908 | 423,165 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 151,881,484 | 151,795,627 | 1,518.81 | 1,517.96 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 214,070,773 | 213,984,916 | 2,140.71 | 2,139.85 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 342,716 | 256,848 | 342,716 | 256,848 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,758 | 7,291 | 92,758 | 7,291 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,142,119 | 7,056,345 | 71,421.19 | 70,563.45 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,670,149 | 2,584,759 | 83,442.16 | 80,773.72 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,212 | 92,322 | 177,212 | 92,322 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,484 | 91,594 | 176,484 | 91,594 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,192 | 96,302 | 60,397.33 | 32,100.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,126 | 101,852 | 187,126 | 101,852 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,067 | 325,713 | 15,810.27 | 12,527.42 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,763 | 302,310 | 19,388.15 | 15,115.50 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 335,644 | 250,155 | 22,376.27 | 16,677 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,625 | 348,735 | 4,336.25 | 3,487.35 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 359,244 | 274,354 | 3,592.44 | 2,743.54 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 358,937 | 273,547 | 358,937 | 273,547 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 198,743 | 113,853 | 198,743 | 113,853 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 254,596 | 169,706 | 7,956.12 | 5,303.31 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,238 | 92,348 | 177,238 | 92,348 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,436 | 145,546 | 7,201.12 | 4,548.31 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,483 | 91,593 | 176,483 | 91,593 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 356,831 | 271,441 | 356,831 | 271,441 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,500,373 | 1,414,983 | 46,886.66 | 44,218.22 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 383,577 | 298,187 | 383,577 | 298,187 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,337 | 10,447 | 95,337 | 10,447 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 438,272 | 353,382 | 4,382.72 | 3,533.82 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 273,032 | 188,142 | 8,532.25 | 5,879.44 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,909 | 349,019 | 4,339.09 | 3,490.19 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 431,384 | 346,494 | 4,313.84 | 3,464.94 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 195,022 | 110,132 | 195,022 | 110,132 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,324 | 10,434 | 95,324 | 10,434 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 178,745 | 93,855 | 178,745 | 93,855 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 176,061 | 91,171 | 176,061 | 91,171 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 244,845 | 157,570 | 244,845 | 157,570 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 280,750 | 195,860 | 8,773.44 | 6,120.62 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 321,472 | 236,582 | 13,394.67 | 9,857.58 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 2,889,346 | 2,803,733 | 28,893.46 | 28,037.33 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 554,892 | 470,002 | 5,548.92 | 4,700.02 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,626 | 129,736 | 214,626 | 129,736 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 320,419 | 235,529 | 10,013.09 | 7,360.28 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 356,118 | 270,728 | 356,118 | 270,728 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 382,864 | 297,474 | 382,864 | 297,474 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 357,365 | 272,475 | 14,294.60 | 10,899 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 360,523 | 275,633 | 14,420.92 | 11,025.32 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 387,548 | 302,158 | 387,548 | 302,158 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,573 | 107,183 | 192,573 | 107,183 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,515 | 9,625 | 94,515 | 9,625 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 358,924 | 273,534 | 358,924 | 273,534 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 384,925 | 299,535 | 384,925 | 299,535 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 389,644 | 304,254 | 389,644 | 304,254 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 175,982 | 90,592 | 175,982 | 90,592 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 434,755 | 349,865 | 4,347.55 | 3,498.65 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 431,068 | 346,178 | 4,310.68 | 3,461.78 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 359,610 | 274,720 | 3,596.10 | 2,747.20 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 358,168 | 273,278 | 3,581.68 | 2,732.78 |
| radix-map | retained | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 957,530,920 | 956,673,180 | 95,753.09 | 95,667.32 |
| radix-map | retained | 10,000 | clear_step32 | 32 / entries | 1 | 5,737,624 | 5,652,234 | 179,300.75 | 176,632.31 |
| radix-map | retained | 10,000 | contains_key_hit | 1 / calls | 1 | 258,161 | 173,271 | 258,161 | 173,271 |
| radix-map | retained | 10,000 | contains_key_miss | 1 / calls | 1 | 97,565 | 12,675 | 97,565 | 12,675 |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,192 | 96,302 | 60,397.33 | 32,100.67 |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,943 | 101,690 | 186,943 | 101,690 |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,942 | 326,434 | 15,843.92 | 12,555.15 |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,575 | 302,067 | 19,378.75 | 15,103.35 |
| radix-map | retained | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 335,209 | 250,080 | 22,347.27 | 16,672 |
| radix-map | retained | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 28,013,568 | 27,928,678 | 2,801.36 | 2,792.87 |
| radix-map | retained | 10,000 | cursor_values_full | 10,000 / entries | 1 | 18,337,127 | 18,252,237 | 1,833.71 | 1,825.22 |
| radix-map | retained | 10,000 | edit_hit_single | 1 / calls | 1 | 449,272 | 363,882 | 449,272 | 363,882 |
| radix-map | retained | 10,000 | first | 1 / calls | 1 | 288,274 | 203,384 | 288,274 | 203,384 |
| radix-map | retained | 10,000 | get_hit_batch32 | 32 / keys | 1 | 1,166,010 | 1,081,120 | 36,437.81 | 33,785 |
| radix-map | retained | 10,000 | get_hit_single | 1 / calls | 1 | 258,187 | 173,297 | 258,187 | 173,297 |
| radix-map | retained | 10,000 | get_miss_batch32 | 32 / keys | 1 | 185,909 | 101,019 | 5,809.66 | 3,156.84 |
| radix-map | retained | 10,000 | get_miss_single | 1 / calls | 1 | 97,564 | 12,674 | 97,564 | 12,674 |
| radix-map | retained | 10,000 | insert_existing_single | 1 / calls | 1 | 446,217 | 360,827 | 446,217 | 360,827 |
| radix-map | retained | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,580,031 | 1,494,263 | 49,375.97 | 46,695.72 |
| radix-map | retained | 10,000 | insert_new_single | 1 / calls | 1 | 556,235 | 470,374 | 556,235 | 470,374 |
| radix-map | retained | 10,000 | is_empty | 1 / calls | 1 | 95,457 | 10,567 | 95,457 | 10,567 |
| radix-map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 26,237,115 | 26,152,225 | 2,623.71 | 2,615.22 |
| radix-map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 1,162,443 | 1,077,553 | 36,326.34 | 33,673.53 |
| radix-map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 25,767,452 | 25,682,562 | 2,576.75 | 2,568.26 |
| radix-map | retained | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 27,803,427 | 27,718,537 | 2,780.34 | 2,771.85 |
| radix-map | retained | 10,000 | last | 1 / calls | 1 | 187,621 | 102,731 | 187,621 | 102,731 |
| radix-map | retained | 10,000 | len | 1 / calls | 1 | 95,444 | 10,554 | 95,444 | 10,554 |
| radix-map | retained | 10,000 | longest_prefix_hit | 1 / calls | 1 | 259,585 | 174,695 | 259,585 | 174,695 |
| radix-map | retained | 10,000 | longest_prefix_miss | 1 / calls | 1 | 97,144 | 12,254 | 97,144 | 12,254 |
| radix-map | retained | 10,000 | new_empty | 1 / calls | 1 | 244,845 | 157,570 | 244,845 | 157,570 |
| radix-map | retained | 10,000 | page_first32 | 32 / entries | 1 | 1,171,142 | 1,086,122 | 36,598.19 | 33,941.31 |
| radix-map | retained | 10,000 | page_seek75_next32 | 32 / entries | 1 | 1,170,902 | 1,085,882 | 36,590.69 | 33,933.81 |
| radix-map | retained | 10,000 | populate | 10,000 / entry | 20 | 516,121,512 | 514,411,579 | 51,612.15 | 51,441.16 |
| radix-map | retained | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,093,720 | 2,008,830 | 8,178.59 | 7,846.99 |
| radix-map | retained | 10,000 | prefix_miss | 1 / calls | 1 | 113,388 | 28,498 | 113,388 | 28,498 |
| radix-map | retained | 10,000 | prefix_page32 | 32 / entries | 1 | 1,223,789 | 1,138,769 | 38,243.41 | 35,586.53 |
| radix-map | retained | 10,000 | put_existing_single | 1 / calls | 1 | 445,504 | 360,114 | 445,504 | 360,114 |
| radix-map | retained | 10,000 | put_new_single | 1 / calls | 1 | 555,522 | 469,661 | 555,522 | 469,661 |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 1,216,350 | 1,131,460 | 38,010.94 | 35,358.12 |
| radix-map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 1,217,061 | 1,132,041 | 38,033.16 | 35,376.28 |
| radix-map | retained | 10,000 | remove_hit_single | 1 / calls | 1 | 577,363 | 491,973 | 577,363 | 491,973 |
| radix-map | retained | 10,000 | remove_miss_single | 1 / calls | 1 | 106,182 | 20,792 | 106,182 | 20,792 |
| radix-map | retained | 10,000 | storage | 1 / calls | 1 | 94,515 | 9,625 | 94,515 | 9,625 |
| radix-map | retained | 10,000 | swap_existing_single | 1 / calls | 1 | 449,259 | 363,869 | 449,259 | 363,869 |
| radix-map | retained | 10,000 | swap_new_single | 1 / calls | 1 | 558,664 | 472,803 | 558,664 | 472,803 |
| radix-map | retained | 10,000 | take_hit_single | 1 / calls | 1 | 580,408 | 495,018 | 580,408 | 495,018 |
| radix-map | retained | 10,000 | take_miss_single | 1 / calls | 1 | 97,063 | 11,673 | 97,063 | 11,673 |
| radix-map | retained | 10,000 | try_next_full | 10,000 / entries | 1 | 25,926,698 | 25,841,808 | 2,592.67 | 2,584.18 |
| radix-map | retained | 10,000 | try_next_key_full | 10,000 / entries | 1 | 27,803,111 | 27,718,221 | 2,780.31 | 2,771.82 |
| radix-map | retained | 10,000 | values_full | 10,000 / entries | 1 | 18,337,493 | 18,252,603 | 1,833.75 | 1,825.26 |
| radix-map | retained | 10,000 | values_try_next_full | 10,000 / entries | 1 | 18,276,651 | 18,191,761 | 1,827.67 | 1,819.18 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 15,808,087,971 | 15,799,682,119 | 158,080.88 | 157,996.82 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,050,009 | 9,964,619 | 314,062.78 | 311,394.34 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,770 | 253,880 | 338,770 | 253,880 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,042 | 173,152 | 258,042 | 173,152 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 181,192 | 96,302 | 60,397.33 | 32,100.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 186,943 | 101,690 | 186,943 | 101,690 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 411,942 | 326,434 | 15,843.92 | 12,555.15 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 387,575 | 302,067 | 19,378.75 | 15,103.35 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 335,209 | 250,080 | 22,347.27 | 16,672 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 279,007,324 | 278,922,434 | 2,790.07 | 2,789.22 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 182,207,636 | 182,122,746 | 1,822.08 | 1,821.23 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 546,464 | 461,074 | 546,464 | 461,074 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,340 | 300,450 | 385,340 | 300,450 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,065,333 | 3,980,443 | 127,041.66 | 124,388.84 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 338,796 | 253,906 | 338,796 | 253,906 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,173 | 276,283 | 11,286.66 | 8,633.84 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,041 | 173,151 | 258,041 | 173,151 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 542,800 | 457,410 | 542,800 | 457,410 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,754,131 | 3,668,741 | 117,316.59 | 114,648.16 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 749,921 | 664,531 | 749,921 | 664,531 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,457 | 10,567 | 95,457 | 10,567 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 283,707,065 | 283,622,175 | 2,837.07 | 2,836.22 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,466,607 | 2,381,717 | 77,081.47 | 74,428.66 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 279,007,402 | 278,922,512 | 2,790.07 | 2,789.23 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 276,907,183 | 276,822,293 | 2,769.07 | 2,768.22 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 374,567 | 289,677 | 374,567 | 289,677 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,444 | 10,554 | 95,444 | 10,554 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,196 | 255,306 | 340,196 | 255,306 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,623 | 172,733 | 257,623 | 172,733 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 244,845 | 157,570 | 244,845 | 157,570 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,468,145 | 2,383,125 | 77,129.53 | 74,472.66 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,913,981 | 2,828,961 | 91,061.91 | 88,405.03 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 10,192,121,965 | 10,175,358,455 | 101,921.22 | 101,753.58 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 10,003,132 | 9,918,242 | 39,074.73 | 38,743.13 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,505 | 18,615 | 103,505 | 18,615 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,653,346 | 2,568,326 | 82,917.06 | 80,260.19 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 542,087 | 456,697 | 542,087 | 456,697 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 749,208 | 663,818 | 749,208 | 663,818 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,915,986 | 2,831,096 | 91,124.56 | 88,471.75 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,916,951 | 2,831,931 | 91,154.72 | 88,497.84 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 778,022 | 692,632 | 778,022 | 692,632 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,254 | 207,864 | 293,254 | 207,864 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,515 | 9,625 | 94,515 | 9,625 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 546,451 | 461,061 | 546,451 | 461,061 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 752,827 | 667,437 | 752,827 | 667,437 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 781,676 | 696,286 | 781,676 | 696,286 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,540 | 172,150 | 257,540 | 172,150 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 280,606,648 | 280,521,758 | 2,806.07 | 2,805.22 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 276,906,867 | 276,821,977 | 2,769.07 | 2,768.22 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 182,207,796 | 182,122,906 | 1,822.08 | 1,821.23 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 181,607,160 | 181,522,270 | 1,816.07 | 1,815.22 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 7,789,738 | 7,703,614 | 77,897.38 | 77,036.14 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 2,882,916 | 2,797,176 | 90,091.12 | 87,411.75 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,875 | 18,635 | 103,875 | 18,635 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,988 | 17,748 | 102,988 | 17,748 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,908 | 97,796 | 60,969.33 | 32,598.67 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 191,855 | 106,359 | 191,855 | 106,359 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 506,750 | 420,853 | 19,490.38 | 16,186.65 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 480,650 | 395,080 | 24,032.50 | 19,754 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 427,064 | 341,307 | 28,470.93 | 22,753.80 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 456,033 | 370,793 | 4,560.33 | 3,707.93 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 381,652 | 296,412 | 3,816.52 | 2,964.12 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 368,063 | 282,323 | 368,063 | 282,323 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 125,410 | 40,170 | 125,410 | 40,170 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 334,637 | 249,397 | 10,457.41 | 7,793.66 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 103,905 | 18,665 | 103,905 | 18,665 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,389 | 220,149 | 9,543.41 | 6,879.66 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,991 | 17,751 | 102,991 | 17,751 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 363,591 | 277,851 | 363,591 | 277,851 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,553,055 | 1,467,315 | 48,532.97 | 45,853.59 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 388,538 | 302,798 | 388,538 | 302,798 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,323 | 11,097 | 96,323 | 11,097 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 460,680 | 375,440 | 4,606.80 | 3,754.40 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 284,628 | 199,388 | 8,894.62 | 6,230.88 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 456,317 | 371,077 | 4,563.17 | 3,710.77 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,792 | 368,552 | 4,537.92 | 3,685.52 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 121,689 | 36,449 | 121,689 | 36,449 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,310 | 11,084 | 96,310 | 11,084 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 105,412 | 20,172 | 105,412 | 20,172 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,569 | 17,329 | 102,569 | 17,329 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 406,116 | 318,505 | 406,116 | 318,505 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 292,357 | 207,106 | 9,136.16 | 6,472.06 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 331,500 | 246,249 | 13,812.50 | 10,260.38 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 2,938,932 | 2,852,861 | 29,389.32 | 28,528.61 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 599,156 | 513,916 | 5,991.56 | 5,139.16 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,663 | 55,423 | 140,663 | 55,423 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 331,586 | 246,335 | 10,362.06 | 7,697.97 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 362,878 | 277,138 | 362,878 | 277,138 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 387,825 | 302,085 | 387,825 | 302,085 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 367,720 | 282,480 | 14,708.80 | 11,299.20 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 370,692 | 285,441 | 14,827.68 | 11,417.64 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 396,029 | 310,289 | 396,029 | 310,289 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 119,265 | 33,525 | 119,265 | 33,525 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,501 | 10,275 | 95,501 | 10,275 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 368,050 | 282,310 | 368,050 | 282,310 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 392,093 | 306,353 | 392,093 | 306,353 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 400,491 | 314,751 | 400,491 | 314,751 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 102,674 | 16,934 | 102,674 | 16,934 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 457,163 | 371,923 | 4,571.63 | 3,719.23 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,476 | 368,236 | 4,534.76 | 3,682.36 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 382,018 | 296,778 | 3,820.18 | 2,967.78 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 380,576 | 295,336 | 3,805.76 | 2,953.36 |
| radix-map | stable | 10,000 | clear_all_bounded | 10,000 / entries | 10 | 1,044,639,791 | 1,043,778,551 | 104,463.98 | 104,377.86 |
| radix-map | stable | 10,000 | clear_step32 | 32 / entries | 1 | 6,329,135 | 6,243,395 | 197,785.47 | 195,106.09 |
| radix-map | stable | 10,000 | contains_key_hit | 1 / calls | 1 | 106,619 | 21,396 | 106,619 | 21,396 |
| radix-map | stable | 10,000 | contains_key_miss | 1 / calls | 1 | 101,697 | 16,440 | 101,697 | 16,440 |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,114 | 97,916 | 61,038 | 32,638.67 |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,668 | 186,193 | 271,668 | 186,193 |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 511,882 | 426,180 | 19,687.77 | 16,391.54 |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 482,800 | 397,319 | 24,140 | 19,865.95 |
| radix-map | stable | 10,000 | corpus32_range | 15 / auxiliary entries | 1 | 428,559 | 342,959 | 28,570.60 | 22,863.93 |
| radix-map | stable | 10,000 | cursor_keys_full | 10,000 / entries | 1 | 29,777,011 | 29,691,771 | 2,977.70 | 2,969.18 |
| radix-map | stable | 10,000 | cursor_values_full | 10,000 / entries | 1 | 20,100,570 | 20,015,330 | 2,010.06 | 2,001.53 |
| radix-map | stable | 10,000 | edit_hit_single | 1 / calls | 1 | 541,976 | 456,236 | 541,976 | 456,236 |
| radix-map | stable | 10,000 | first | 1 / calls | 1 | 137,707 | 52,467 | 137,707 | 52,467 |
| radix-map | stable | 10,000 | get_hit_batch32 | 32 / keys | 1 | 628,518 | 543,396 | 19,641.19 | 16,981.12 |
| radix-map | stable | 10,000 | get_hit_single | 1 / calls | 1 | 107,697 | 22,457 | 107,697 | 22,457 |
| radix-map | stable | 10,000 | get_miss_batch32 | 32 / keys | 1 | 302,074 | 216,962 | 9,439.81 | 6,780.06 |
| radix-map | stable | 10,000 | get_miss_single | 1 / calls | 1 | 101,696 | 16,439 | 101,696 | 16,439 |
| radix-map | stable | 10,000 | insert_existing_single | 1 / calls | 1 | 375,789 | 290,049 | 375,789 | 290,049 |
| radix-map | stable | 10,000 | insert_new_batch32 | 32 / entries | 1 | 1,754,188 | 1,668,124 | 54,818.38 | 52,128.88 |
| radix-map | stable | 10,000 | insert_new_single | 1 / calls | 1 | 716,727 | 630,499 | 716,727 | 630,499 |
| radix-map | stable | 10,000 | is_empty | 1 / calls | 1 | 96,443 | 11,217 | 96,443 | 11,217 |
| radix-map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 28,000,558 | 27,915,318 | 2,800.06 | 2,791.53 |
| radix-map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 536,805 | 451,565 | 16,775.16 | 14,111.41 |
| radix-map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 27,530,895 | 27,445,655 | 2,753.09 | 2,744.57 |
| radix-map | stable | 10,000 | keys_try_next_full | 10,000 / entries | 1 | 29,566,870 | 29,481,630 | 2,956.69 | 2,948.16 |
| radix-map | stable | 10,000 | last | 1 / calls | 1 | 111,881 | 26,624 | 111,881 | 26,624 |
| radix-map | stable | 10,000 | len | 1 / calls | 1 | 96,430 | 11,204 | 96,430 | 11,204 |
| radix-map | stable | 10,000 | longest_prefix_hit | 1 / calls | 1 | 108,043 | 22,807 | 108,043 | 22,807 |
| radix-map | stable | 10,000 | longest_prefix_miss | 1 / calls | 1 | 101,272 | 16,015 | 101,272 | 16,015 |
| radix-map | stable | 10,000 | new_empty | 1 / calls | 1 | 406,120 | 318,509 | 406,120 | 318,509 |
| radix-map | stable | 10,000 | page_first32 | 32 / entries | 1 | 544,992 | 459,741 | 17,031 | 14,366.91 |
| radix-map | stable | 10,000 | page_seek75_next32 | 32 / entries | 1 | 625,962 | 540,711 | 19,561.31 | 16,897.22 |
| radix-map | stable | 10,000 | populate | 10,000 / entry | 20 | 545,095,871 | 543,381,075 | 54,509.59 | 54,338.11 |
| radix-map | stable | 10,000 | prefix_iter_group | 256 / entries | 1 | 2,143,516 | 2,058,276 | 8,373.11 | 8,040.14 |
| radix-map | stable | 10,000 | prefix_miss | 1 / calls | 1 | 117,186 | 31,929 | 117,186 | 31,929 |
| radix-map | stable | 10,000 | prefix_page32 | 32 / entries | 1 | 518,755 | 433,504 | 16,211.09 | 13,547 |
| radix-map | stable | 10,000 | put_existing_single | 1 / calls | 1 | 375,076 | 289,336 | 375,076 | 289,336 |
| radix-map | stable | 10,000 | put_new_single | 1 / calls | 1 | 716,014 | 629,786 | 716,014 | 629,786 |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 32 / entries | 1 | 670,516 | 585,276 | 20,953.62 | 18,289.88 |
| radix-map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 672,687 | 587,436 | 21,021.47 | 18,357.38 |
| radix-map | stable | 10,000 | remove_hit_single | 1 / calls | 1 | 748,976 | 663,236 | 748,976 | 663,236 |
| radix-map | stable | 10,000 | remove_miss_single | 1 / calls | 1 | 110,467 | 24,710 | 110,467 | 24,710 |
| radix-map | stable | 10,000 | storage | 1 / calls | 1 | 95,501 | 10,275 | 95,501 | 10,275 |
| radix-map | stable | 10,000 | swap_existing_single | 1 / calls | 1 | 541,963 | 456,223 | 541,963 | 456,223 |
| radix-map | stable | 10,000 | swap_new_single | 1 / calls | 1 | 720,194 | 633,966 | 720,194 | 633,966 |
| radix-map | stable | 10,000 | take_hit_single | 1 / calls | 1 | 755,153 | 669,413 | 755,153 | 669,413 |
| radix-map | stable | 10,000 | take_miss_single | 1 / calls | 1 | 101,379 | 15,622 | 101,379 | 15,622 |
| radix-map | stable | 10,000 | try_next_full | 10,000 / entries | 1 | 27,690,141 | 27,604,901 | 2,769.01 | 2,760.49 |
| radix-map | stable | 10,000 | try_next_key_full | 10,000 / entries | 1 | 29,566,554 | 29,481,314 | 2,956.66 | 2,948.13 |
| radix-map | stable | 10,000 | values_full | 10,000 / entries | 1 | 20,100,936 | 20,015,696 | 2,010.09 | 2,001.57 |
| radix-map | stable | 10,000 | values_try_next_full | 10,000 / entries | 1 | 20,040,094 | 19,954,854 | 2,004.01 | 1,995.49 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,132,570,481 | 17,124,130,329 | 171,325.70 | 171,241.30 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 10,712,340 | 10,626,600 | 334,760.62 | 332,081.25 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 108,078 | 22,855 | 108,078 | 22,855 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,191 | 21,968 | 107,191 | 21,968 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 183,114 | 97,916 | 61,038 | 32,638.67 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 271,668 | 186,193 | 271,668 | 186,193 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 591,864 | 506,162 | 22,764 | 19,467.77 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 562,782 | 477,301 | 28,139.10 | 23,865.05 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 508,550 | 422,950 | 33,903.33 | 28,196.67 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 295,779,175 | 295,693,935 | 2,957.79 | 2,956.94 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 198,979,487 | 198,894,247 | 1,989.79 | 1,988.94 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 560,402 | 474,662 | 560,402 | 474,662 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 154,413 | 69,173 | 154,413 | 69,173 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 542,396 | 457,274 | 16,949.88 | 14,289.81 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 107,869 | 22,629 | 107,869 | 22,629 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 593,148 | 508,026 | 18,535.88 | 15,875.81 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,955 | 21,715 | 106,955 | 21,715 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 391,966 | 306,226 | 391,966 | 306,226 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,842,027 | 3,756,405 | 120,063.34 | 117,387.66 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 839,404 | 753,664 | 839,404 | 753,664 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,443 | 11,217 | 96,443 | 11,217 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 300,478,916 | 300,393,676 | 3,004.79 | 3,003.94 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 320,609 | 235,369 | 10,019.03 | 7,355.28 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 295,779,253 | 295,694,013 | 2,957.79 | 2,956.94 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 293,679,034 | 293,593,794 | 2,936.79 | 2,935.94 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 143,640 | 58,400 | 143,640 | 58,400 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,430 | 11,204 | 96,430 | 11,204 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 109,504 | 24,268 | 109,504 | 24,268 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,772 | 21,536 | 106,772 | 21,536 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 406,120 | 318,509 | 406,120 | 318,509 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 322,147 | 236,777 | 10,067.09 | 7,399.28 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 530,148 | 444,778 | 16,567.12 | 13,899.31 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 10,797,284,698 | 10,780,477,868 | 107,972.85 | 107,804.78 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 2,532,512 | 2,447,272 | 9,892.62 | 9,559.66 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,690 | 19,464 | 104,690 | 19,464 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 427,114 | 341,744 | 13,347.31 | 10,679.50 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 391,253 | 305,513 | 391,253 | 305,513 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 838,691 | 752,951 | 838,691 | 752,951 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 604,974 | 519,734 | 18,905.44 | 16,241.69 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 613,160 | 527,790 | 19,161.25 | 16,493.44 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 790,701 | 704,961 | 790,701 | 704,961 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 142,352 | 56,612 | 142,352 | 56,612 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,501 | 10,275 | 95,501 | 10,275 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 560,389 | 474,649 | 560,389 | 474,649 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 846,923 | 761,183 | 846,923 | 761,183 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 799,127 | 713,387 | 799,127 | 713,387 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 106,638 | 20,898 | 106,638 | 20,898 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 297,378,499 | 297,293,259 | 2,973.78 | 2,972.93 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 293,678,718 | 293,593,478 | 2,936.79 | 2,935.93 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 198,979,647 | 198,894,407 | 1,989.80 | 1,988.94 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 198,379,011 | 198,293,771 | 1,983.79 | 1,982.94 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,555,049 | 1,469,184 | 48,595.28 | 45,912 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 311,884 | 225,988 | 311,884 | 225,988 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 199,140 | 113,244 | 199,140 | 113,244 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,312 | 10,422 | 95,312 | 10,422 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,318 | 10,428 | 95,318 | 10,428 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,020,980 | 2,935,344 | 30,209.80 | 29,353.44 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,099,356 | 1,013,491 | 34,354.88 | 31,671.59 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 197,025 | 111,129 | 197,025 | 111,129 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 197,025 | 111,129 | 197,025 | 111,129 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,651 | 13,755 | 99,651 | 13,755 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,405 | 13,509 | 99,405 | 13,509 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 197,260 | 111,364 | 197,260 | 111,364 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 107,363 | 22,089 | 107,363 | 22,089 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 101,825 | 16,551 | 101,825 | 16,551 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 273,273 | 187,999 | 2,732.73 | 1,879.99 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 216,421 | 131,147 | 2,164.21 | 1,311.47 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 211,343 | 126,069 | 2,113.43 | 1,260.69 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 635,949 | 550,675 | 6,359.49 | 5,506.75 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 195,639 | 110,365 | 1,956.39 | 1,103.65 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 111,620 | 26,346 | 111,620 | 26,346 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 100,300 | 15,026 | 100,300 | 15,026 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 141,007 | 55,878 | 141,007 | 55,878 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,229,789 | 3,144,038 | 100,930.91 | 98,251.19 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,024,216 | 938,320 | 1,024,216 | 938,320 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,021,308 | 935,412 | 1,021,308 | 935,412 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 95,432 | 10,542 | 95,432 | 10,542 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 95,438 | 10,548 | 95,438 | 10,548 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 550,772,216 | 549,056,978 | 55,077.22 | 54,905.70 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 5,126,503 | 5,040,752 | 160,203.22 | 157,523.50 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 933,404 | 847,508 | 933,404 | 847,508 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 933,404 | 847,508 | 933,404 | 847,508 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,660 | 93,764 | 179,660 | 93,764 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,414 | 93,518 | 179,414 | 93,518 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 933,284 | 847,388 | 933,284 | 847,388 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 794,774 | 709,500 | 794,774 | 709,500 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 181,821 | 96,547 | 181,821 | 96,547 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 21,757,911 | 21,672,637 | 2,175.79 | 2,167.26 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 13,937,858 | 13,852,584 | 1,393.79 | 1,385.26 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 14,285,652 | 14,200,378 | 1,428.57 | 1,420.04 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 55,953,014 | 55,867,740 | 5,595.30 | 5,586.77 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 12,177,951 | 12,092,677 | 1,217.80 | 1,209.27 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 877,605 | 792,331 | 877,605 | 792,331 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 180,296 | 95,022 | 180,296 | 95,022 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 895,718 | 810,325 | 895,718 | 810,325 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,682,705 | 3,596,954 | 115,084.53 | 112,404.81 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,568,793 | 1,482,897 | 1,568,793 | 1,482,897 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,417 | 1,105,521 | 1,191,417 | 1,105,521 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,432 | 10,542 | 95,432 | 10,542 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,438 | 10,548 | 95,438 | 10,548 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,960,727,577 | 8,943,917,005 | 89,607.28 | 89,439.17 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,431,840 | 22,346,089 | 700,995 | 698,315.28 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,710,592 | 2,624,696 | 2,710,592 | 2,624,696 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,710,592 | 2,624,696 | 2,710,592 | 2,624,696 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 179,829 | 93,933 | 179,829 | 93,933 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 179,804 | 93,908 | 179,804 | 93,908 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,709,288 | 2,623,392 | 2,709,288 | 2,623,392 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 788,561 | 703,287 | 788,561 | 703,287 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 181,931 | 96,657 | 181,931 | 96,657 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 214,831,931 | 214,746,657 | 2,148.32 | 2,147.47 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 137,262,113 | 137,176,839 | 1,372.62 | 1,371.77 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 140,747,128 | 140,661,854 | 1,407.47 | 1,406.62 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 557,677,701 | 557,592,427 | 5,576.78 | 5,575.92 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 119,724,977 | 119,639,703 | 1,197.25 | 1,196.40 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,148,934 | 2,063,660 | 2,148,934 | 2,063,660 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 180,437 | 95,163 | 180,437 | 95,163 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 980,799 | 895,670 | 980,799 | 895,670 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,572,480 | 1,486,279 | 49,140 | 46,446.22 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 473,638 | 387,419 | 473,638 | 387,419 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 363,131 | 276,912 | 363,131 | 276,912 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 96,104 | 10,992 | 96,104 | 10,992 |
| rtree | stable | 100 | len | 1 / call | 1 | 96,110 | 10,998 | 96,110 | 10,998 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,231,674 | 3,145,697 | 32,316.74 | 31,456.97 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,301,156 | 1,214,955 | 40,661.12 | 37,967.34 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 361,138 | 274,885 | 361,138 | 274,885 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 361,138 | 274,885 | 361,138 | 274,885 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 182,894 | 96,675 | 182,894 | 96,675 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 182,449 | 96,196 | 182,449 | 96,196 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 361,664 | 275,445 | 361,664 | 275,445 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 191,438 | 105,807 | 191,438 | 105,807 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 184,941 | 99,310 | 184,941 | 99,310 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 370,444 | 284,813 | 3,704.44 | 2,848.13 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 310,751 | 225,120 | 3,107.51 | 2,251.20 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 306,384 | 220,753 | 3,063.84 | 2,207.53 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 773,909 | 688,278 | 7,739.09 | 6,882.78 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 292,107 | 206,476 | 2,921.07 | 2,064.76 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 196,128 | 110,497 | 196,128 | 110,497 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 183,416 | 97,785 | 183,416 | 97,785 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 228,809 | 143,323 | 228,809 | 143,323 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,453,388 | 3,367,291 | 107,918.38 | 105,227.84 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,109,602 | 1,023,484 | 1,109,602 | 1,023,484 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,106,302 | 1,020,184 | 1,106,302 | 1,020,184 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 96,338 | 11,112 | 96,338 | 11,112 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 96,344 | 11,118 | 96,344 | 11,118 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 569,604,600 | 567,881,854 | 56,960.46 | 56,788.19 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,278,409 | 5,192,312 | 164,950.28 | 162,259.75 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 939,194 | 852,931 | 939,194 | 852,931 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 939,194 | 852,931 | 939,194 | 852,931 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 182,682 | 96,564 | 182,682 | 96,564 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 182,478 | 96,215 | 182,478 | 96,215 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 939,398 | 853,280 | 939,398 | 853,280 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 488,301 | 402,660 | 488,301 | 402,660 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 184,953 | 99,312 | 184,953 | 99,312 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 23,646,448 | 23,560,807 | 2,364.64 | 2,356.08 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 16,215,667 | 16,130,026 | 1,621.57 | 1,613.00 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 16,288,617 | 16,202,976 | 1,628.86 | 1,620.30 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 61,954,556 | 61,868,915 | 6,195.46 | 6,186.89 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 14,162,302 | 14,076,661 | 1,416.23 | 1,407.67 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 651,962 | 566,321 | 651,962 | 566,321 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 183,428 | 97,787 | 183,428 | 97,787 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 514,282 | 428,807 | 514,282 | 428,807 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,898,045 | 3,811,948 | 121,813.91 | 119,123.38 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,730,970 | 1,644,852 | 1,730,970 | 1,644,852 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,276,335 | 1,190,217 | 1,276,335 | 1,190,217 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,338 | 11,112 | 96,338 | 11,112 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,344 | 11,118 | 96,344 | 11,118 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,233,294,001 | 9,216,402,071 | 92,332.94 | 92,164.02 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,873,792 | 19,787,695 | 621,056 | 618,365.47 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,248,374 | 2,162,111 | 2,248,374 | 2,162,111 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,248,374 | 2,162,111 | 2,248,374 | 2,162,111 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 182,857 | 96,739 | 182,857 | 96,739 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 182,874 | 96,611 | 182,874 | 96,611 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,249,739 | 2,163,621 | 2,249,739 | 2,163,621 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 561,084 | 475,443 | 561,084 | 475,443 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 185,069 | 99,428 | 185,069 | 99,428 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 233,737,589 | 233,651,948 | 2,337.38 | 2,336.52 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 159,848,311 | 159,762,670 | 1,598.48 | 1,597.63 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 160,506,988 | 160,421,347 | 1,605.07 | 1,604.21 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 617,728,604 | 617,642,963 | 6,177.29 | 6,176.43 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 139,452,389 | 139,366,748 | 1,394.52 | 1,393.67 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,617,317 | 1,531,676 | 1,617,317 | 1,531,676 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 183,575 | 97,934 | 183,575 | 97,934 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 677,208 | 591,733 | 677,208 | 591,733 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 110,123 | 24,849 | 110,123 | 24,849 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 162,501 | 77,227 | 1,625.01 | 772.27 |
| set | retained | 100 | any-first | 1 / keys | 1 | 110,105 | 24,831 | 110,105 | 24,831 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 162,481 | 77,207 | 1,624.81 | 772.07 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 1,086,964 | 1,001,190 | 10,869.64 | 10,011.90 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 569,504 | 483,730 | 17,797 | 15,116.56 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 91,660 | 6,270 | 91,660 | 6,270 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 294,696 | 209,453 | 9,209.25 | 6,545.41 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 382,932 | 297,689 | 11,966.62 | 9,302.78 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 4,977,178 | 4,889,532 | 49,771.78 | 48,895.32 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,809,524 | 4,723,761 | 48,095.24 | 47,237.61 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,622,814 | 2,535,054 | 26,228.14 | 25,350.54 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 2,991,577 | 2,905,803 | 29,915.77 | 29,058.03 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,376,643 | 1,291,014 | 43,020.09 | 40,344.19 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,828,391 | 1,742,762 | 57,137.22 | 54,461.31 |
| set | retained | 100 | find-first | 1 / keys | 1 | 110,071 | 24,797 | 110,071 | 24,797 |
| set | retained | 100 | find-last | 100 / keys | 1 | 162,162 | 76,888 | 1,621.62 | 768.88 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 162,250 | 76,976 | 1,622.50 | 769.76 |
| set | retained | 100 | first | 1 / call | 1 | 110,472 | 25,198 | 110,472 | 25,198 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 161,485 | 76,211 | 1,614.85 | 762.11 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 162,176 | 76,902 | 1,621.76 | 769.02 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,793,308 | 4,705,635 | 47,933.08 | 47,056.35 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 294,505 | 209,262 | 9,203.28 | 6,539.44 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 382,325 | 297,082 | 11,947.66 | 9,283.81 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,358,683 | 1,272,940 | 42,458.84 | 39,779.38 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,810,708 | 1,724,965 | 56,584.62 | 53,905.16 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 212,946 | 127,172 | 212,946 | 127,172 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,634,069 | 2,546,309 | 26,340.69 | 25,463.09 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 2,939,517 | 2,853,743 | 29,395.17 | 28,537.43 |
| set | retained | 100 | is-empty | 1 / call | 1 | 95,308 | 10,418 | 95,308 | 10,418 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 120,886 | 35,612 | 4,835.44 | 1,424.48 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 163,362 | 78,088 | 1,633.62 | 780.88 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 124,014 | 38,740 | 3,875.44 | 1,210.62 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 131,513 | 46,239 | 4,109.78 | 1,444.97 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 170,167 | 84,893 | 1,701.67 | 848.93 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 126,608 | 41,334 | 3,956.50 | 1,291.69 |
| set | retained | 100 | last | 1 / call | 1 | 114,254 | 28,980 | 114,254 | 28,980 |
| set | retained | 100 | len | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| set | retained | 100 | new-empty | 1 / call | 1 | 255,640 | 168,365 | 255,640 | 168,365 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,326,363 | 2,240,589 | 72,698.84 | 70,018.41 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,322,699 | 2,236,925 | 72,584.34 | 69,903.91 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,538,060 | 4,452,463 | 45,380.60 | 44,524.63 |
| set | retained | 100 | range-empty | 1 / call | 1 | 110,120 | 24,846 | 110,120 | 24,846 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 135,901 | 50,627 | 4,246.91 | 1,582.09 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 141,778 | 56,504 | 4,430.56 | 1,765.75 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 135,465 | 50,191 | 4,233.28 | 1,568.47 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 141,992 | 56,718 | 4,437.25 | 1,772.44 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 91,114 | 6,224 | 91,114 | 6,224 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 708,006 | 622,263 | 22,125.19 | 19,445.72 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,318,463 | 2,232,720 | 72,451.97 | 69,772.50 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,488,341 | 3,402,567 | 34,883.41 | 34,025.67 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 707,482 | 621,739 | 22,108.81 | 19,429.34 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,327,067 | 2,241,324 | 72,720.84 | 70,041.38 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,376,481 | 1,290,852 | 43,015.03 | 40,339.12 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,828,229 | 1,742,600 | 57,132.16 | 54,456.25 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 239,438 | 154,164 | 2,394.38 | 1,541.64 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 123,211 | 37,937 | 3,850.34 | 1,185.53 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 125,671 | 40,397 | 3,927.22 | 1,262.41 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,429,867 | 7,342,107 | 74,298.67 | 73,421.07 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,278,370 | 9,106,822 | 46,391.85 | 45,534.11 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 191,145 | 105,871 | 191,145 | 105,871 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,692,773 | 6,607,499 | 669.28 | 660.75 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 191,127 | 105,853 | 191,127 | 105,853 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,692,753 | 6,607,479 | 669.28 | 660.75 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 126,272,376 | 125,414,647 | 12,627.24 | 12,541.46 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,103,599 | 1,017,825 | 34,487.47 | 31,807.03 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 91,780 | 6,390 | 91,780 | 6,390 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 492,607 | 407,478 | 15,393.97 | 12,733.69 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 770,001 | 684,872 | 24,062.53 | 21,402.25 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 503,626,657 | 503,538,984 | 50,362.67 | 50,353.90 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 509,070,742 | 508,213,013 | 50,907.07 | 50,821.30 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 257,088,603 | 257,000,843 | 25,708.86 | 25,700.08 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 324,491,703 | 323,633,963 | 32,449.17 | 32,363.40 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,692,552 | 1,606,778 | 52,892.25 | 50,211.81 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,277,590 | 2,191,816 | 71,174.69 | 68,494.25 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 191,093 | 105,819 | 191,093 | 105,819 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,672,634 | 6,587,360 | 667.26 | 658.74 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,672,722 | 6,587,448 | 667.27 | 658.74 |
| set | retained | 10,000 | first | 1 / call | 1 | 191,494 | 106,220 | 191,494 | 106,220 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,661,937 | 6,576,663 | 666.19 | 657.67 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,722,028 | 6,636,754 | 672.20 | 663.68 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 495,051,792 | 494,964,119 | 49,505.18 | 49,496.41 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 492,800 | 407,671 | 15,400 | 12,739.72 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 769,778 | 684,649 | 24,055.56 | 21,395.28 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,696,129 | 1,610,500 | 53,004.03 | 50,328.12 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,266,327 | 2,180,698 | 70,822.72 | 68,146.81 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 546,288 | 460,514 | 546,288 | 460,514 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 257,003,991 | 256,916,231 | 25,700.40 | 25,691.62 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 327,079,795 | 326,222,055 | 32,707.98 | 32,622.21 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 95,428 | 10,538 | 95,428 | 10,538 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 456,422 | 371,148 | 14,263.19 | 11,598.38 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,782,614 | 6,697,340 | 678.26 | 669.73 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 285,335 | 200,061 | 8,916.72 | 6,251.91 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 487,389 | 402,115 | 15,230.91 | 12,566.09 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,102,636 | 7,017,362 | 710.26 | 701.74 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 478,466 | 393,192 | 14,952.06 | 12,287.25 |
| set | retained | 10,000 | last | 1 / call | 1 | 382,880 | 297,606 | 382,880 | 297,606 |
| set | retained | 10,000 | len | 1 / call | 1 | 95,437 | 10,547 | 95,437 | 10,547 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 255,640 | 168,365 | 255,640 | 168,365 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 2,572,569 | 2,486,795 | 80,392.78 | 77,712.34 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 2,663,657 | 2,577,883 | 83,239.28 | 80,558.84 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 494,382,722 | 492,668,264 | 49,438.27 | 49,266.83 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 356,041 | 270,767 | 356,041 | 270,767 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 456,137 | 370,863 | 14,254.28 | 11,589.47 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 482,843 | 397,569 | 15,088.84 | 12,424.03 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 455,747 | 370,473 | 14,242.09 | 11,577.28 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 482,403 | 397,129 | 15,075.09 | 12,410.28 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 91,114 | 6,224 | 91,114 | 6,224 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,242,307 | 1,156,678 | 38,822.09 | 36,146.19 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 2,572,805 | 2,487,176 | 80,400.16 | 77,724.25 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 449,241,164 | 448,383,435 | 44,924.12 | 44,838.34 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,241,879 | 1,156,250 | 38,808.72 | 36,132.81 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 2,581,409 | 2,495,780 | 80,669.03 | 77,993.12 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,732,605 | 1,646,831 | 54,143.91 | 51,463.47 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,287,535 | 2,201,761 | 71,485.47 | 68,805.03 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,412,390 | 14,327,116 | 1,441.24 | 1,432.71 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 284,532 | 199,258 | 8,891.62 | 6,226.81 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 477,307 | 392,033 | 14,915.84 | 12,251.03 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 762,591,079 | 762,503,319 | 76,259.11 | 76,250.33 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 952,327,997 | 950,612,517 | 47,616.40 | 47,530.63 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 194,342 | 109,068 | 194,342 | 109,068 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,580,356 | 65,495,082 | 655.80 | 654.95 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 194,324 | 109,050 | 194,324 | 109,050 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,580,336 | 65,495,062 | 655.80 | 654.95 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,052,038,917 | 2,043,633,076 | 20,520.39 | 20,436.33 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,198,605 | 1,112,831 | 37,456.41 | 34,775.97 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 91,780 | 6,390 | 91,780 | 6,390 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 537,549 | 452,420 | 16,798.41 | 14,138.12 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 763,569 | 678,440 | 23,861.53 | 21,201.25 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,156,603,236 | 5,156,515,580 | 51,566.03 | 51,565.16 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,358,149,431 | 5,349,743,590 | 53,581.49 | 53,497.44 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,606,739,158 | 2,606,651,398 | 26,067.39 | 26,066.51 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,517,818,126 | 3,509,412,274 | 35,178.18 | 35,094.12 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,089,447 | 2,003,673 | 65,295.22 | 62,614.78 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,440,765 | 2,354,991 | 76,273.91 | 73,593.47 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 194,290 | 109,016 | 194,290 | 109,016 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,380,217 | 65,294,943 | 653.80 | 652.95 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,380,305 | 65,295,031 | 653.80 | 652.95 |
| set | retained | 100,000 | first | 1 / call | 1 | 194,691 | 109,417 | 194,691 | 109,417 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,279,520 | 65,194,246 | 652.80 | 651.94 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,879,611 | 65,794,337 | 658.80 | 657.94 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 4,995,232,276 | 4,995,144,603 | 49,952.32 | 49,951.45 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 537,742 | 452,613 | 16,804.44 | 14,144.16 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 763,346 | 678,217 | 23,854.56 | 21,194.28 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,094,614 | 2,008,985 | 65,456.69 | 62,780.78 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,432,323 | 2,346,694 | 76,010.09 | 73,334.19 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 545,250 | 459,476 | 545,250 | 459,476 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,606,338,833 | 2,606,251,073 | 26,063.39 | 26,062.51 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,556,403,214 | 3,547,997,362 | 35,564.03 | 35,479.97 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 95,428 | 10,538 | 95,428 | 10,538 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 532,934 | 447,660 | 16,654.19 | 13,989.38 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,480,197 | 66,394,923 | 664.80 | 663.95 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 368,951 | 283,677 | 11,529.72 | 8,864.91 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 498,917 | 413,643 | 15,591.16 | 12,926.34 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 69,657,504 | 69,572,230 | 696.58 | 695.72 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 501,831 | 416,557 | 15,682.22 | 13,017.41 |
| set | retained | 100,000 | last | 1 / call | 1 | 402,841 | 317,567 | 402,841 | 317,567 |
| set | retained | 100,000 | len | 1 / call | 1 | 95,437 | 10,547 | 95,437 | 10,547 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 255,640 | 168,365 | 255,640 | 168,365 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 2,783,393 | 2,697,619 | 86,981.03 | 84,300.59 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 3,287,907 | 3,202,133 | 102,747.09 | 100,066.66 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,056,630,585 | 6,039,827,657 | 60,566.31 | 60,398.28 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 355,709 | 270,435 | 355,709 | 270,435 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 539,929 | 454,655 | 16,872.78 | 14,207.97 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 587,994 | 502,720 | 18,374.81 | 15,710 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 539,465 | 454,191 | 16,858.28 | 14,193.47 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 587,613 | 502,339 | 18,362.91 | 15,698.09 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 91,114 | 6,224 | 91,114 | 6,224 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,221,603 | 1,135,974 | 38,175.09 | 35,499.19 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 2,788,152 | 2,702,523 | 87,129.75 | 84,453.84 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,112,866,771 | 5,104,460,930 | 51,128.67 | 51,044.61 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,221,175 | 1,135,546 | 38,161.72 | 35,485.81 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 2,796,740 | 2,711,111 | 87,398.12 | 84,722.22 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,132,892 | 2,047,118 | 66,652.88 | 63,972.44 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,456,326 | 2,370,552 | 76,760.19 | 74,079.75 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,779,973 | 142,694,699 | 1,427.80 | 1,426.95 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 368,148 | 282,874 | 11,504.62 | 8,839.81 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 500,672 | 415,398 | 15,646 | 12,981.19 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 7,706,798,364 | 7,706,710,604 | 77,067.98 | 77,067.11 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 9,812,297,487 | 9,795,485,783 | 49,061.49 | 48,977.43 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 199,664 | 114,051 | 199,664 | 114,051 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 255,174 | 169,561 | 2,551.74 | 1,695.61 |
| set | stable | 100 | any-first | 1 / keys | 1 | 199,646 | 114,033 | 199,646 | 114,033 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 255,154 | 169,541 | 2,551.54 | 1,695.41 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 1,300,427 | 1,214,314 | 13,004.27 | 12,143.14 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 764,555 | 678,442 | 23,892.34 | 21,201.31 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 92,669 | 7,057 | 92,669 | 7,057 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 515,702 | 430,109 | 16,115.69 | 13,440.91 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 603,938 | 518,345 | 18,873.06 | 16,198.28 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,263,000 | 5,174,993 | 52,630 | 51,749.93 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,105,053 | 5,018,940 | 51,050.53 | 50,189.40 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 2,885,691 | 2,797,570 | 28,856.91 | 27,975.70 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,671,919 | 3,585,806 | 36,719.19 | 35,858.06 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,674,085 | 1,588,106 | 52,315.16 | 49,628.31 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 1,961,457 | 1,875,478 | 61,295.53 | 58,608.69 |
| set | stable | 100 | find-first | 1 / keys | 1 | 199,612 | 113,999 | 199,612 | 113,999 |
| set | stable | 100 | find-last | 100 / keys | 1 | 254,835 | 169,222 | 2,548.35 | 1,692.22 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 254,923 | 169,310 | 2,549.23 | 1,693.10 |
| set | stable | 100 | first | 1 / call | 1 | 200,013 | 114,400 | 200,013 | 114,400 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 254,158 | 168,545 | 2,541.58 | 1,685.45 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 254,849 | 169,236 | 2,548.49 | 1,692.36 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,071,382 | 4,983,370 | 50,713.82 | 49,833.70 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 515,511 | 429,918 | 16,109.72 | 13,434.94 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 603,331 | 517,738 | 18,854.09 | 16,179.31 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,656,125 | 1,570,032 | 51,753.91 | 49,063.50 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 1,943,774 | 1,857,681 | 60,742.94 | 58,052.53 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 382,550 | 296,437 | 382,550 | 296,437 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 2,896,946 | 2,808,825 | 28,969.46 | 28,088.25 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,619,859 | 3,533,746 | 36,198.59 | 35,337.46 |
| set | stable | 100 | is-empty | 1 / call | 1 | 96,133 | 11,021 | 96,133 | 11,021 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 211,210 | 125,597 | 8,448.40 | 5,023.88 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 256,035 | 170,422 | 2,560.35 | 1,704.22 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 214,338 | 128,725 | 6,698.06 | 4,022.66 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 221,837 | 136,224 | 6,932.41 | 4,257 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 262,840 | 177,227 | 2,628.40 | 1,772.27 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 216,932 | 131,319 | 6,779.12 | 4,103.72 |
| set | stable | 100 | last | 1 / call | 1 | 203,795 | 118,182 | 203,795 | 118,182 |
| set | stable | 100 | len | 1 / call | 1 | 96,142 | 11,030 | 96,142 | 11,030 |
| set | stable | 100 | new-empty | 1 / call | 1 | 409,138 | 321,641 | 409,138 | 321,641 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,681,994 | 2,595,881 | 83,812.31 | 81,121.28 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,676,997 | 2,590,884 | 83,656.16 | 80,965.12 |
| set | stable | 100 | populate | 100 / entry | 1 | 4,981,652 | 4,895,705 | 49,816.52 | 48,957.05 |
| set | stable | 100 | range-empty | 1 / call | 1 | 199,661 | 114,048 | 199,661 | 114,048 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 227,008 | 141,395 | 7,094 | 4,418.59 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 232,881 | 147,268 | 7,277.53 | 4,602.12 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 226,568 | 140,955 | 7,080.25 | 4,404.84 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 233,095 | 147,482 | 7,284.22 | 4,608.81 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 91,939 | 6,827 | 91,939 | 6,827 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 928,424 | 842,331 | 29,013.25 | 26,322.84 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,674,367 | 2,588,274 | 83,573.97 | 80,883.56 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,943,681 | 3,857,568 | 39,436.81 | 38,575.68 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 927,900 | 841,807 | 28,996.88 | 26,306.47 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,682,971 | 2,596,878 | 83,842.84 | 81,152.44 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,673,923 | 1,587,944 | 52,310.09 | 49,623.25 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 1,961,295 | 1,875,316 | 61,290.47 | 58,603.62 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 332,111 | 246,498 | 3,321.11 | 2,464.98 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 213,535 | 127,922 | 6,672.97 | 3,997.56 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 215,995 | 130,382 | 6,749.84 | 4,074.44 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,111,478 | 8,023,357 | 81,114.78 | 80,233.57 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,174,882 | 10,002,656 | 50,874.41 | 50,013.28 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 204,407 | 118,794 | 204,407 | 118,794 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,126,640 | 7,041,027 | 712.66 | 704.10 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 204,389 | 118,776 | 204,389 | 118,776 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,126,620 | 7,041,007 | 712.66 | 704.10 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 137,887,948 | 137,026,818 | 13,788.79 | 13,702.68 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 1,324,793 | 1,238,680 | 41,399.78 | 38,708.75 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 93,014 | 7,288 | 93,014 | 7,288 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 825,169 | 739,690 | 25,786.53 | 23,115.31 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,102,563 | 1,017,084 | 34,455.09 | 31,783.88 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 573,240,815 | 573,152,803 | 57,324.08 | 57,315.28 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 577,537,412 | 576,676,282 | 57,753.74 | 57,667.63 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 288,738,087 | 288,649,966 | 28,873.81 | 28,865.00 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 431,606,013 | 430,744,883 | 43,160.60 | 43,074.49 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,101,539 | 2,015,426 | 65,673.09 | 62,982.06 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 2,688,864 | 2,602,751 | 84,027 | 81,335.97 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 204,355 | 118,742 | 204,355 | 118,742 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,106,501 | 7,020,888 | 710.65 | 702.09 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,106,589 | 7,020,976 | 710.66 | 702.10 |
| set | stable | 10,000 | first | 1 / call | 1 | 204,756 | 119,143 | 204,756 | 119,143 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,095,804 | 7,010,191 | 709.58 | 701.02 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,155,895 | 7,070,282 | 715.59 | 707.03 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 564,303,133 | 564,215,121 | 56,430.31 | 56,421.51 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 825,362 | 739,883 | 25,792.56 | 23,121.34 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,102,340 | 1,016,861 | 34,448.12 | 31,776.91 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,105,127 | 2,019,148 | 65,785.22 | 63,098.38 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 2,677,612 | 2,591,633 | 83,675.38 | 80,988.53 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 479,613 | 393,500 | 479,613 | 393,500 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 288,653,475 | 288,565,354 | 28,865.35 | 28,856.54 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 434,193,553 | 433,332,423 | 43,419.36 | 43,333.24 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 96,478 | 11,252 | 96,478 | 11,252 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 231,250 | 145,637 | 7,226.56 | 4,551.16 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,216,481 | 7,130,868 | 721.65 | 713.09 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 219,380 | 133,767 | 6,855.62 | 4,180.22 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 262,217 | 176,604 | 8,194.28 | 5,518.88 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,550,451 | 7,464,838 | 755.05 | 746.48 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 252,511 | 166,898 | 7,890.97 | 5,215.56 |
| set | stable | 10,000 | last | 1 / call | 1 | 236,142 | 150,529 | 236,142 | 150,529 |
| set | stable | 10,000 | len | 1 / call | 1 | 96,487 | 11,261 | 96,487 | 11,261 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 409,138 | 321,527 | 409,138 | 321,527 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,022,007 | 2,935,894 | 94,437.72 | 91,746.69 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,113,601 | 3,027,488 | 97,300.03 | 94,609 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 563,550,593 | 561,831,643 | 56,355.06 | 56,183.16 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 209,303 | 123,690 | 209,303 | 123,690 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 230,965 | 145,352 | 7,217.66 | 4,542.25 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 257,437 | 171,824 | 8,044.91 | 5,369.50 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 230,341 | 144,728 | 7,198.16 | 4,522.75 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 256,997 | 171,384 | 8,031.16 | 5,355.75 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 92,164 | 6,938 | 92,164 | 6,938 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,574,281 | 1,488,302 | 49,196.28 | 46,509.44 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,022,254 | 2,936,275 | 94,445.44 | 91,758.59 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 504,325,905 | 503,464,775 | 50,432.59 | 50,346.48 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,573,853 | 1,487,874 | 49,182.91 | 46,496.06 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,030,858 | 2,944,879 | 94,714.31 | 92,027.47 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,141,592 | 2,055,479 | 66,924.75 | 64,233.72 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,698,809 | 2,612,696 | 84,337.78 | 81,646.75 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,846,257 | 14,760,644 | 1,484.63 | 1,476.06 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 218,577 | 132,964 | 6,830.53 | 4,155.12 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 251,352 | 165,739 | 7,854.75 | 5,179.34 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 870,999,078 | 870,910,957 | 87,099.91 | 87,091.10 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,098,528,045 | 1,096,805,785 | 54,926.40 | 54,840.29 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 207,604 | 121,991 | 207,604 | 121,991 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,145,440 | 69,059,827 | 691.45 | 690.60 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 207,586 | 121,973 | 207,586 | 121,973 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,145,420 | 69,059,807 | 691.45 | 690.60 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 2,181,335,546 | 2,172,896,472 | 21,813.36 | 21,728.96 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 1,395,824 | 1,309,711 | 43,619.50 | 40,928.47 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 93,014 | 7,288 | 93,014 | 7,288 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 950,111 | 864,632 | 29,690.97 | 27,019.75 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,096,131 | 1,010,652 | 34,254.09 | 31,582.88 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 5,918,129,460 | 5,918,041,443 | 59,181.29 | 59,180.41 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 5,863,077,841 | 5,854,638,767 | 58,630.78 | 58,546.39 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,988,113,091 | 2,988,024,970 | 29,881.13 | 29,880.25 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 4,407,958,678 | 4,399,519,604 | 44,079.59 | 43,995.20 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,498,434 | 2,412,321 | 78,076.06 | 75,385.03 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 2,852,039 | 2,765,926 | 89,126.22 | 86,435.19 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 207,552 | 121,939 | 207,552 | 121,939 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,945,301 | 68,859,688 | 689.45 | 688.60 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,945,389 | 68,859,776 | 689.45 | 688.60 |
| set | stable | 100,000 | first | 1 / call | 1 | 207,953 | 122,340 | 207,953 | 122,340 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,844,604 | 68,758,991 | 688.45 | 687.59 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,444,695 | 69,359,082 | 694.45 | 693.59 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 5,753,264,444 | 5,753,176,432 | 57,532.64 | 57,531.76 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 950,304 | 864,825 | 29,697 | 27,025.78 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,095,908 | 1,010,429 | 34,247.12 | 31,575.91 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,503,612 | 2,417,633 | 78,237.88 | 75,551.03 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 2,843,608 | 2,757,629 | 88,862.75 | 86,175.91 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 478,575 | 392,462 | 478,575 | 392,462 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,987,712,766 | 2,987,624,645 | 29,877.13 | 29,876.25 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 4,446,459,782 | 4,438,020,708 | 44,464.60 | 44,380.21 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 96,478 | 11,252 | 96,478 | 11,252 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 227,762 | 142,149 | 7,117.56 | 4,442.16 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,045,281 | 69,959,668 | 700.45 | 699.60 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 222,996 | 137,383 | 6,968.62 | 4,293.22 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 272,229 | 186,616 | 8,507.16 | 5,831.75 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 73,371,796 | 73,286,183 | 733.72 | 732.86 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 275,143 | 189,530 | 8,598.22 | 5,922.81 |
| set | stable | 100,000 | last | 1 / call | 1 | 255,370 | 169,757 | 255,370 | 169,757 |
| set | stable | 100,000 | len | 1 / call | 1 | 96,487 | 11,261 | 96,487 | 11,261 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 409,138 | 321,527 | 409,138 | 321,527 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 3,224,060 | 3,137,947 | 100,751.88 | 98,060.84 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 3,756,162 | 3,670,049 | 117,380.06 | 114,689.03 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 6,842,454,643 | 6,825,608,503 | 68,424.55 | 68,256.09 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 208,971 | 123,358 | 208,971 | 123,358 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 234,757 | 149,144 | 7,336.16 | 4,660.75 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 281,129 | 195,516 | 8,785.28 | 6,109.88 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 234,059 | 148,446 | 7,314.34 | 4,638.94 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 280,706 | 195,093 | 8,772.06 | 6,096.66 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 92,164 | 6,938 | 92,164 | 6,938 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,553,577 | 1,467,598 | 48,549.28 | 45,862.44 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 3,228,830 | 3,142,851 | 100,900.94 | 98,214.09 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 5,670,057,370 | 5,661,618,296 | 56,700.57 | 56,616.18 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,553,149 | 1,467,170 | 48,535.91 | 45,849.06 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 3,237,418 | 3,151,439 | 101,169.31 | 98,482.47 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,541,879 | 2,455,766 | 79,433.72 | 76,742.69 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,867,600 | 2,781,487 | 89,612.50 | 86,921.47 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,345,057 | 146,259,444 | 1,463.45 | 1,462.59 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 222,193 | 136,580 | 6,943.53 | 4,268.12 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 273,984 | 188,371 | 8,562 | 5,886.59 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 8,907,561,373 | 8,907,473,252 | 89,075.61 | 89,074.73 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 11,141,641,565 | 11,124,763,417 | 55,708.21 | 55,623.82 |

## Bloom filter observations

The fixture uses 12 bits per configured item and seed 0. Each row queries 4,096 deterministic keys absent from the inserted set. An independent hash/bit model verifies the membership outputs and reported filter information. Raw 0/1 observations remain in `steps.csv` and `api.json.gz`. This is an observed rate for this fixture, not a false-positive guarantee for other distributions or an exact set size. Repeated deterministic trials are not independent random samples.

| Placement | Configured capacity | Trial | Absent probes | False positives | Observed rate |
|---|---:|---:|---:|---:|---:|
| retained | 100 | 1 | 4,096 | 12 | 0.2930% |
| retained | 10,000 | 1 | 4,096 | 15 | 0.3662% |
| retained | 100,000 | 1 | 4,096 | 26 | 0.6348% |
| stable | 100 | 1 | 4,096 | 12 | 0.2930% |
| stable | 10,000 | 1 | 4,096 | 15 | 0.3662% |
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
| radix-map | retained | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 41,472 (-819,200) |
| radix-map | retained | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 876,288 → 876,288 (0) |
| radix-map | retained | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 861,184 (512) |
| radix-map | retained | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 860,672 (840,960) |
| radix-map | retained | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
| radix-map | retained | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 860,672 → 860,672 (0) |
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
| radix-map | stable | 10,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 41,472 (-819,200) |
| radix-map | stable | 10,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 876,288 → 876,288 (0) |
| radix-map | stable | 10,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 861,184 (512) |
| radix-map | stable | 10,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 860,672 (840,960) |
| radix-map | stable | 10,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
| radix-map | stable | 10,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 860,672 → 860,672 (0) |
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
- Archived raw-file SHA-256: `4d558dda35437a42daf46fd2ad248748b180765a91d33aa2988c8b39f5fd2c7b` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,030,719 | `1510cc8782e04e4fe13ac1e59d4f6c37f0d2317930f51cf7777fa5eba342aa5a` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,030,764 | `a20c07a995521ee78ecf2aad37b568610000882080dda515fb53bf8e5f4f9b75` |
| [blob-retained](artifacts/blob-retained.wasm) | 983,030 | `8cefad5178d0bb9f2013a5ffe3aebfb6b86e395adbc332ba6176e362652dbd86` |
| [blob-stable](artifacts/blob-stable.wasm) | 983,054 | `6cd4233a34f75ed2d52f568822f339d5db2f5b75099defa36b47322b56a9c99c` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,026,243 | `61b84911533270e62d2b9a93bf5161a27b8e38755d6e12e7028c258ad9e9aa2d` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,026,168 | `51467715275398146e739edd5b42a31a5d05db9343e0ea91d48c3d935f740e2e` |
| [cell-retained](artifacts/cell-retained.wasm) | 982,102 | `e2fd71e595f0b2e5371f56917fc4b1a6790ed6149497d4c0f08d5d4a91fd5ef3` |
| [cell-stable](artifacts/cell-stable.wasm) | 982,147 | `3cfffa23a45f6f163f4f12102537ee749b1304261cd8ceffe2b193a7e2b78c17` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,030,458 | `5be676d9b65d26b48cea423a5d1d2aa8930f33ef8e9a0d21093b9880d00b958d` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,030,503 | `87c9fb60a97ad7f3b4c2657d08c119eb20eb9dbcfbfd2d809d0165a31e2d9a0e` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,087,552 | `22dc92fbcf6443063848709501af3aeadc84407991732612edc260b614dbd976` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,087,605 | `deda31b973323100e5814817cbfae48c382321e000a628f37516bf7f0f21f07f` |
| [hash-set-retained](artifacts/hash-set-retained.wasm) | 1,069,966 | `978c4dd9f7d18bac8f9b582a98cdfe3dfc479bf01fe6101d689403c86fcdec93` |
| [hash-set-stable](artifacts/hash-set-stable.wasm) | 1,070,019 | `2bc216074c4867bbacc269b5e6857437439b9bdb8b0a8b084b42123dd6147480` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,027,244 | `1da08973335216791aa21b1de70d48232a4df5379cdaa27e7a6ad8f892b24016` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,027,289 | `897a5542c2a708c9f457bc0e08d3b7eb6aeeab9999761dd4321095d3d979d596` |
| [map-retained](artifacts/map-retained.wasm) | 1,250,454 | `3503116ca6f56ebd101bc445b14dffb4ca82cf5ef56f4453ed83e959a50bdb10` |
| [map-stable](artifacts/map-stable.wasm) | 1,249,460 | `9ee530c26024b9e1c6783e2cfc7dc13a61192eca282574417674763019343175` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,085,795 | `59d5c1d391b459a8e6b6e2c79a4361d8c60388558d2218f323ffffdbee2082f6` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,085,850 | `e7d1d25dd823765cf3d8bfd4fb7093aee2fb508280e251aa776cac36005858ff` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,078,748 | `03f9dda43bca6e462b2122006f0c50f1dcc9d49c87e2d28cacd74695c93694fa` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,078,801 | `b7389910f857ea51272b5f55fbf1bf6a5b0ca09d8082c950817f606b81aae7b4` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,008,997 | `51e935f6a92c2f309c5f642024f3eb91b31ed629a6e9f244556739729b74e58a` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,009,021 | `6378df7f08c58c6fc31530d0585a7d93938c623e41052f9b8eed156a4f385520` |
| [set-retained](artifacts/set-retained.wasm) | 1,176,760 | `260362974a3988a5a75812752a352d233395b97e795205b2363f9955c8eb4a59` |
| [set-stable](artifacts/set-stable.wasm) | 1,176,832 | `b446396c95aa50fc105889655e0235d1ea4c81ed153e7c5c27c6e2d00957e6b7` |
