# cdk-rsx collection API benchmark — 2026-10-16 21:42:18 UTC

Full default matrix: 2,004 cases, 6,012 verified samples, 22,050 measured canister messages; 3 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

Raw verified outputs and per-message snapshots: [api.json](api.json). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

This execution combines 3,489 complete serial samples with 2,523 samples from disjoint parallel PocketIC instances, all using identical frozen runner and Wasm artifacts. An additional 184-sample concurrent Map control matched every serial instruction, output and memory field exactly and is excluded from these totals. The [merge provenance](merge-provenance.json) records every selected cohort, original input and orchestration tool. Interrupted partial work and startup failures caused by overlong Unix-socket paths remain archived; short temporary paths fixed the launcher.

## Measurement boundaries

performance_counter(0). Body includes root scope admission/finalization; inner includes module field access, collection operation, output allocation/checksum. Candid decoding/encoding, request construction, snapshot control, preparation, verification and memory queries excluded. Read workloads execute as updates with immutable scoped access.

The inner counter also includes benchmark service dispatch through `Request.operation`. **Messages** counts separate measured canister calls with separate commits, not IC deterministic time-slicing rounds.

Each row reports the median of measured totals, and divides that median by the declared number of units. Operations that stream or clear in several bounded messages sum those measured messages. Setup and verification are outside the timed samples. `populate` measures construction of the initial population; it does not imply separate timing of every constructor. The raw run records its setup and output checks. Cell and Blob sizes denote bytes; other collection sizes denote entries unless the case unit says otherwise.

Wasm/stable figures are committed IC capacities. Store counters are separately named and may overlap; do not add allocated, reserved and pooled bytes. Net means after minus before, including negative changes. The maximum observed committed snapshot samples message boundaries; it is **not an intra-call memory peak**. Allocation traffic, temporary peak heap, dirty pages and billed cycles are **unavailable** unless explicitly recorded by the runner. No absent metric is zero-filled. One trial supplies no repeatability evidence; repeated deterministic trials do not cover other payload types or key distributions.

This is the current RSX API suite. It does not establish a comparison with mo:fast or upstream stable structures; such comparisons require matched workloads and recorded reference runs.

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 354,925 | 257,408 | 11,091.41 | 8,044 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 192,874 | 95,326 | 192,874 | 95,326 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 106,041 | 12,530 | 106,041 | 12,530 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 183,930 | 90,419 | 5,747.81 | 2,825.59 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 108,009 | 14,498 | 108,009 | 14,498 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 106,269 | 12,758 | 106,269 | 12,758 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 105,923 | 12,412 | 105,923 | 12,412 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 133,866 | 40,355 | 2,624.82 | 791.27 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 158,746 | 65,235 | 1,587.46 | 652.35 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 133,859 | 40,348 | 2,624.69 | 791.14 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 158,739 | 65,228 | 1,587.39 | 652.28 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 133,888 | 40,377 | 2,625.25 | 791.71 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 158,768 | 65,257 | 1,587.68 | 652.57 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 106,833 | 13,322 | 106,833 | 13,322 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 123,461 | 29,950 | 3,858.16 | 935.94 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 157,079 | 63,568 | 1,570.79 | 635.68 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 122,924 | 29,413 | 3,841.38 | 919.16 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 112,983 | 19,472 | 3,530.72 | 608.50 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 107,749 | 14,238 | 107,749 | 14,238 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 107,464 | 13,953 | 107,464 | 13,953 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 156,733 | 63,222 | 1,567.33 | 632.22 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 122,880 | 29,369 | 3,840 | 917.78 |
| append-log | retained | 100 | len | 1 / call | 1 | 105,932 | 12,421 | 105,932 | 12,421 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 106,041 | 12,530 | 106,041 | 12,530 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 727,529 | 630,122 | 7,275.29 | 6,301.22 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 239,434 | 141,886 | 2,394.34 | 1,418.86 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 203,079 | 105,531 | 6,346.22 | 3,297.84 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 108,710 | 11,162 | 108,710 | 11,162 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 192,049 | 94,501 | 192,049 | 94,501 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 105,642 | 12,131 | 105,642 | 12,131 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 112,636 | 19,125 | 3,519.88 | 597.66 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 109,199 | 15,688 | 13,649.88 | 1,961 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 515,488 | 418,085 | 16,109 | 13,065.16 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 363,273 | 265,725 | 363,273 | 265,725 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 106,041 | 12,530 | 106,041 | 12,530 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 360,104 | 266,711 | 11,253.25 | 8,334.72 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 188,371 | 94,860 | 188,371 | 94,860 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 106,269 | 12,758 | 106,269 | 12,758 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 106,043 | 12,532 | 106,043 | 12,532 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,748,288 | 2,654,777 | 549.55 | 530.85 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,388,008 | 5,294,497 | 538.80 | 529.45 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,748,281 | 2,654,770 | 549.55 | 530.85 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,388,001 | 5,294,490 | 538.80 | 529.45 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,748,545 | 2,655,051 | 549.60 | 530.90 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,388,265 | 5,294,771 | 538.83 | 529.48 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 106,833 | 13,322 | 106,833 | 13,322 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 203,823 | 110,312 | 6,369.47 | 3,447.25 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,297,241 | 5,203,730 | 529.72 | 520.37 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 122,924 | 29,413 | 3,841.38 | 919.16 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 193,258 | 99,747 | 6,039.31 | 3,117.09 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 188,111 | 94,600 | 188,111 | 94,600 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 187,826 | 94,315 | 187,826 | 94,315 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,187,995 | 5,094,484 | 518.80 | 509.45 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 203,242 | 109,731 | 6,351.31 | 3,429.09 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 106,052 | 12,541 | 106,052 | 12,541 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 106,041 | 12,530 | 106,041 | 12,530 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 57,942,777 | 55,994,571 | 5,794.28 | 5,599.46 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 300,147 | 202,599 | 1,172.45 | 791.40 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 206,060 | 108,512 | 6,439.38 | 3,391 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 108,710 | 11,162 | 108,710 | 11,162 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 192,049 | 94,501 | 192,049 | 94,501 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 105,642 | 12,131 | 105,642 | 12,131 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 192,911 | 99,400 | 6,028.47 | 3,106.25 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 189,199 | 95,688 | 23,649.88 | 11,961 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 675,888 | 578,485 | 21,121.50 | 18,077.66 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 352,874 | 255,326 | 352,874 | 255,326 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 106,041 | 12,530 | 106,041 | 12,530 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,410,964 | 1,317,571 | 44,092.62 | 41,174.09 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 268,733 | 175,222 | 268,733 | 175,222 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 106,269 | 12,758 | 106,269 | 12,758 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 106,043 | 12,532 | 106,043 | 12,532 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,271,414 | 26,177,903 | 525.42 | 523.55 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,513,842 | 52,420,331 | 525.14 | 524.20 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,271,407 | 26,177,896 | 525.42 | 523.55 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,513,835 | 52,420,324 | 525.14 | 524.20 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,271,671 | 26,178,177 | 525.42 | 523.55 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,514,099 | 52,420,605 | 525.14 | 524.21 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 106,833 | 13,322 | 106,833 | 13,322 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 284,185 | 190,674 | 8,880.78 | 5,958.56 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,613,075 | 51,519,564 | 516.13 | 515.20 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 122,924 | 29,413 | 3,841.38 | 919.16 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 273,179 | 179,668 | 8,536.84 | 5,614.62 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 268,473 | 174,962 | 268,473 | 174,962 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 268,188 | 174,677 | 268,188 | 174,677 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,513,829 | 50,420,318 | 505.14 | 504.20 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 283,604 | 190,093 | 8,862.62 | 5,940.41 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 106,052 | 12,541 | 106,052 | 12,541 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 106,041 | 12,530 | 106,041 | 12,530 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 610,753,254 | 591,660,898 | 6,107.53 | 5,916.61 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 383,523 | 285,975 | 1,498.14 | 1,117.09 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 286,482 | 188,934 | 8,952.56 | 5,904.19 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 108,710 | 11,162 | 108,710 | 11,162 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 192,049 | 94,501 | 192,049 | 94,501 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 105,642 | 12,131 | 105,642 | 12,131 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 272,832 | 179,321 | 8,526 | 5,603.78 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 189,199 | 95,688 | 23,649.88 | 11,961 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 508,261 | 410,169 | 15,883.16 | 12,817.78 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 354,756 | 256,633 | 354,756 | 256,633 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 188,197 | 94,111 | 188,197 | 94,111 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 265,732 | 171,646 | 8,304.12 | 5,363.94 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 190,093 | 96,007 | 190,093 | 96,007 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 188,425 | 94,339 | 188,425 | 94,339 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 188,079 | 93,993 | 188,079 | 93,993 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 221,062 | 126,976 | 4,334.55 | 2,489.73 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 250,950 | 156,864 | 2,509.50 | 1,568.64 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 221,055 | 126,969 | 4,334.41 | 2,489.59 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 250,943 | 156,857 | 2,509.43 | 1,568.57 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 221,080 | 126,985 | 4,334.90 | 2,489.90 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 250,968 | 156,873 | 2,509.68 | 1,568.73 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 188,901 | 94,815 | 188,901 | 94,815 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 208,681 | 114,595 | 6,521.28 | 3,581.09 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 249,283 | 155,197 | 2,492.83 | 1,551.97 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 208,232 | 114,146 | 6,507.25 | 3,567.06 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 196,698 | 102,504 | 6,146.81 | 3,203.25 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 189,729 | 95,643 | 189,729 | 95,643 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 189,441 | 95,469 | 189,441 | 95,469 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 248,937 | 154,851 | 2,489.37 | 1,548.51 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 208,100 | 114,014 | 6,503.12 | 3,562.94 |
| append-log | stable | 100 | len | 1 / call | 1 | 188,088 | 94,002 | 188,088 | 94,002 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 188,197 | 94,111 | 188,197 | 94,111 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 854,750 | 756,768 | 8,547.50 | 7,567.68 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 398,105 | 299,982 | 3,981.05 | 2,999.82 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 364,281 | 266,158 | 11,383.78 | 8,317.44 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 190,866 | 92,743 | 190,866 | 92,743 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 354,024 | 255,901 | 354,024 | 255,901 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 187,798 | 93,712 | 187,798 | 93,712 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 196,351 | 102,157 | 6,135.97 | 3,192.41 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 192,632 | 98,546 | 24,079 | 12,318.25 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 668,545 | 570,567 | 20,892.03 | 17,830.22 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 524,106 | 425,983 | 524,106 | 425,983 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 188,197 | 94,111 | 188,197 | 94,111 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 358,229 | 264,261 | 11,194.66 | 8,258.16 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 190,367 | 96,281 | 190,367 | 96,281 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 188,425 | 94,339 | 188,425 | 94,339 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 188,199 | 94,113 | 188,199 | 94,113 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,336,732 | 3,242,646 | 667.21 | 648.40 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,402,620 | 6,308,534 | 640.26 | 630.85 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,336,725 | 3,242,639 | 667.21 | 648.40 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,402,613 | 6,308,527 | 640.26 | 630.85 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,336,985 | 3,242,929 | 667.26 | 648.46 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,402,873 | 6,308,817 | 640.29 | 630.88 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 188,901 | 94,815 | 188,901 | 94,815 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 288,955 | 194,869 | 9,029.84 | 6,089.66 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,311,853 | 6,217,767 | 631.19 | 621.78 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 208,232 | 114,146 | 6,507.25 | 3,567.06 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 278,341 | 184,169 | 8,698.16 | 5,755.28 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 190,003 | 95,917 | 190,003 | 95,917 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 189,838 | 95,743 | 189,838 | 95,743 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,202,607 | 6,108,521 | 620.26 | 610.85 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 288,374 | 194,288 | 9,011.69 | 6,071.50 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 188,208 | 94,122 | 188,208 | 94,122 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 188,197 | 94,111 | 188,197 | 94,111 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 57,497,037 | 55,536,993 | 5,749.70 | 5,553.70 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 454,206 | 356,083 | 1,774.24 | 1,390.95 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 366,762 | 268,639 | 11,461.31 | 8,394.97 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 190,866 | 92,743 | 190,866 | 92,743 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 354,024 | 255,901 | 354,024 | 255,901 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 187,798 | 93,712 | 187,798 | 93,712 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 277,994 | 183,822 | 8,687.31 | 5,744.44 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 192,857 | 98,657 | 24,107.12 | 12,332.12 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 668,857 | 570,879 | 20,901.78 | 17,839.97 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 514,756 | 416,633 | 514,756 | 416,633 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 188,197 | 94,111 | 188,197 | 94,111 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 846,449 | 752,481 | 26,451.53 | 23,515.03 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 270,641 | 176,555 | 270,641 | 176,555 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 188,425 | 94,339 | 188,425 | 94,339 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 188,199 | 94,113 | 188,199 | 94,113 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,416,042 | 31,321,956 | 628.31 | 626.43 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,640,910 | 62,546,824 | 626.41 | 625.47 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,416,035 | 31,321,949 | 628.31 | 626.43 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,640,903 | 62,546,817 | 626.41 | 625.47 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,416,295 | 31,322,239 | 628.31 | 626.43 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,641,163 | 62,547,107 | 626.41 | 625.47 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 188,901 | 94,815 | 188,901 | 94,815 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 289,229 | 195,143 | 9,038.41 | 6,098.22 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,740,143 | 61,646,057 | 617.40 | 616.46 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 208,232 | 114,146 | 6,507.25 | 3,567.06 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 276,956 | 182,756 | 8,654.88 | 5,711.12 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 270,277 | 176,191 | 270,277 | 176,191 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 270,112 | 176,017 | 270,112 | 176,017 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,640,897 | 60,546,811 | 606.41 | 605.47 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 288,648 | 194,562 | 9,020.25 | 6,080.06 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 188,208 | 94,122 | 188,208 | 94,122 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 188,197 | 94,111 | 188,197 | 94,111 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 611,127,827 | 591,918,924 | 6,111.28 | 5,919.19 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 536,878 | 438,755 | 2,097.18 | 1,713.89 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 447,096 | 348,973 | 13,971.75 | 10,905.41 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 190,866 | 92,743 | 190,866 | 92,743 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 354,024 | 255,901 | 354,024 | 255,901 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 187,798 | 93,712 | 187,798 | 93,712 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 276,609 | 182,409 | 8,644.03 | 5,700.28 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 192,857 | 98,657 | 24,107.12 | 12,332.12 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 197,719 | 100,668 | 197,719 | 100,668 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 408,694 | 311,378 | 25.54 | 19.46 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 106,992 | 9,941 | 106,992 | 9,941 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 105,727 | 12,291 | 105,727 | 12,291 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 133,116 | 39,680 | 1,331.16 | 396.80 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 121,212 | 27,776 | 1,212.12 | 277.76 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 117,208 | 23,772 | 1,831.38 | 371.44 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 107,280 | 13,844 | 107,280 | 13,844 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 117,936 | 24,500 | 2,358.72 | 490 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 106,098 | 12,662 | 106,098 | 12,662 |
| blob | retained | 100 | finish | 1 / call | 1 | 188,416 | 91,365 | 188,416 | 91,365 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 106,976 | 9,915 | 106,976 | 9,915 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 106,002 | 12,566 | 106,002 | 12,566 |
| blob | retained | 100 | len | 1 / call | 1 | 106,010 | 12,574 | 106,010 | 12,574 |
| blob | retained | 100 | populate | 100 / byte | 1 | 398,482 | 301,321 | 3,984.82 | 3,013.21 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 116,719 | 23,283 | 7,294.94 | 1,455.19 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 106,409 | 12,973 | 106,409 | 12,973 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 117,159 | 23,723 | 1,830.61 | 370.67 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 117,615 | 24,179 | 1,176.15 | 241.79 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 117,097 | 23,661 | 2,341.94 | 473.22 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 107,078 | 13,642 | 107,078 | 13,642 |
| blob | retained | 100 | stats | 1 / call | 1 | 105,935 | 12,499 | 105,935 | 12,499 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 358,198 | 260,899 | 358,198 | 260,899 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 408,677 | 311,378 | 25.54 | 19.46 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 107,471 | 10,172 | 107,471 | 10,172 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 105,975 | 12,533 | 105,975 | 12,533 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 312,070 | 218,634 | 31.21 | 21.86 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 311,472 | 218,036 | 31.15 | 21.80 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 117,208 | 23,772 | 1,831.38 | 371.44 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 107,280 | 13,844 | 107,280 | 13,844 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 198,697 | 105,261 | 1,552.32 | 822.35 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 106,098 | 12,662 | 106,098 | 12,662 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 188,895 | 91,596 | 188,895 | 91,596 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 106,965 | 9,904 | 106,965 | 9,904 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 106,002 | 12,566 | 106,002 | 12,566 |
| blob | retained | 10,000 | len | 1 / call | 1 | 106,010 | 12,574 | 106,010 | 12,574 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 408,516 | 311,090 | 40.85 | 31.11 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 196,719 | 103,283 | 12,294.94 | 6,455.19 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 106,409 | 12,973 | 106,409 | 12,973 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 117,159 | 23,723 | 1,830.61 | 370.67 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 311,237 | 217,683 | 31.12 | 21.77 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 197,895 | 104,459 | 1,546.05 | 816.09 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 107,069 | 13,633 | 107,069 | 13,633 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 105,935 | 12,499 | 105,935 | 12,499 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 358,234 | 260,919 | 358,234 | 260,919 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 408,713 | 311,398 | 25.54 | 19.46 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 107,497 | 10,182 | 107,497 | 10,182 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 106,446 | 12,775 | 106,446 | 12,775 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,362,135 | 1,268,445 | 13.62 | 12.68 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,518,903 | 1,425,213 | 15.19 | 14.25 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 117,948 | 24,258 | 1,842.94 | 379.03 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 108,014 | 14,324 | 108,014 | 14,324 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 199,226 | 105,536 | 1,556.45 | 824.50 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 106,827 | 13,137 | 106,827 | 13,137 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 188,921 | 91,606 | 188,921 | 91,606 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 107,452 | 10,136 | 107,452 | 10,136 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 106,718 | 13,028 | 106,718 | 13,028 |
| blob | retained | 100,000 | len | 1 / call | 1 | 106,726 | 13,036 | 106,726 | 13,036 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,305,667 | 2,623,723 | 33.06 | 26.24 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 207,023 | 113,333 | 1,617.37 | 885.41 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 107,139 | 13,449 | 107,139 | 13,449 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 117,899 | 24,209 | 1,842.17 | 378.27 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,810,246 | 1,716,556 | 18.10 | 17.17 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 198,649 | 104,959 | 1,551.95 | 819.99 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 107,820 | 14,130 | 107,820 | 14,130 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 106,651 | 12,961 | 106,651 | 12,961 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 359,406 | 261,780 | 359,406 | 261,780 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 569,989 | 472,098 | 35.62 | 29.51 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 189,148 | 91,522 | 189,148 | 91,522 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 187,769 | 93,872 | 187,769 | 93,872 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 214,817 | 120,806 | 2,148.17 | 1,208.06 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 202,913 | 108,902 | 2,029.13 | 1,089.02 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 198,909 | 104,898 | 3,107.95 | 1,639.03 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 189,432 | 95,434 | 189,432 | 95,434 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 199,633 | 105,635 | 3,992.66 | 2,112.70 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 188,254 | 94,243 | 188,254 | 94,243 |
| blob | stable | 100 | finish | 1 / call | 1 | 270,572 | 172,946 | 270,572 | 172,946 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 189,132 | 91,496 | 189,132 | 91,496 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 188,158 | 94,147 | 188,158 | 94,147 |
| blob | stable | 100 | len | 1 / call | 1 | 188,166 | 94,155 | 188,166 | 94,155 |
| blob | stable | 100 | populate | 100 / byte | 1 | 393,203 | 295,225 | 3,932.03 | 2,952.25 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 198,414 | 104,295 | 12,400.88 | 6,518.44 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 188,565 | 94,554 | 188,565 | 94,554 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 198,860 | 104,849 | 3,107.19 | 1,638.27 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 199,302 | 105,187 | 1,993.02 | 1,051.87 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 198,792 | 104,673 | 3,975.84 | 2,093.46 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 189,234 | 95,223 | 189,234 | 95,223 |
| blob | stable | 100 | stats | 1 / call | 1 | 188,091 | 94,080 | 188,091 | 94,080 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 359,885 | 262,011 | 359,885 | 262,011 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 569,972 | 472,098 | 35.62 | 29.51 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 189,627 | 91,753 | 189,627 | 91,753 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 188,013 | 94,110 | 188,013 | 94,110 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 313,771 | 219,760 | 31.38 | 21.98 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 312,687 | 218,676 | 31.27 | 21.87 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 198,909 | 104,898 | 3,107.95 | 1,639.03 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 189,436 | 95,425 | 189,436 | 95,425 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 200,398 | 106,387 | 1,565.61 | 831.15 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 188,254 | 94,243 | 188,254 | 94,243 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 271,051 | 173,177 | 271,051 | 173,177 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 189,121 | 91,485 | 189,121 | 91,485 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 188,158 | 94,147 | 188,158 | 94,147 |
| blob | stable | 10,000 | len | 1 / call | 1 | 188,166 | 94,155 | 188,166 | 94,155 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 403,223 | 305,108 | 40.32 | 30.51 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 198,414 | 104,295 | 12,400.88 | 6,518.44 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 188,565 | 94,554 | 188,565 | 94,554 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 198,860 | 104,849 | 3,107.19 | 1,638.27 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 312,938 | 218,809 | 31.29 | 21.88 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 199,590 | 105,471 | 1,559.30 | 823.99 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 189,225 | 95,214 | 189,225 | 95,214 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 188,091 | 94,080 | 188,091 | 94,080 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 439,921 | 342,031 | 439,921 | 342,031 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 734,106 | 636,216 | 45.88 | 39.76 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 189,653 | 91,763 | 189,653 | 91,763 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 188,602 | 94,356 | 188,602 | 94,356 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,441,742 | 1,347,477 | 14.42 | 13.47 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,592,678 | 1,498,413 | 15.93 | 14.98 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 199,649 | 105,384 | 3,119.52 | 1,646.62 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 190,166 | 95,892 | 190,166 | 95,892 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 280,927 | 186,653 | 2,194.74 | 1,458.23 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 188,975 | 94,692 | 188,975 | 94,692 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 271,077 | 173,187 | 271,077 | 173,187 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 189,604 | 91,704 | 189,604 | 91,704 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 188,870 | 94,596 | 188,870 | 94,596 |
| blob | stable | 100,000 | len | 1 / call | 1 | 188,878 | 94,604 | 188,878 | 94,604 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 4,093,598 | 3,407,191 | 40.94 | 34.07 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 208,403 | 114,138 | 1,628.15 | 891.70 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 189,295 | 95,030 | 189,295 | 95,030 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 199,600 | 105,335 | 3,118.75 | 1,645.86 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,889,853 | 1,795,588 | 18.90 | 17.96 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 280,378 | 186,113 | 2,190.45 | 1,454.01 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 189,968 | 95,685 | 189,968 | 95,685 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 188,803 | 94,529 | 188,803 | 94,529 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 198,227 | 100,768 | 1,982.27 | 1,007.68 |
| cell | retained | 100 | get | 100 / byte | 1 | 111,417 | 17,899 | 1,114.17 | 178.99 |
| cell | retained | 100 | populate | 1 / set | 1 | 200,921 | 103,762 | 200,921 | 103,762 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 221,498 | 124,049 | 221,498 | 124,049 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 198,554 | 101,105 | 198,554 | 101,105 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 198,993 | 101,534 | 198,993 | 101,534 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 217,837 | 120,388 | 217,837 | 120,388 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 194,768 | 97,332 | 194,768 | 97,332 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 195,398 | 97,939 | 195,398 | 97,939 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 488,539 | 391,080 | 48.85 | 39.11 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 290,051 | 196,533 | 29.01 | 19.65 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 387,967 | 290,808 | 387,967 | 290,808 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 487,737 | 390,013 | 487,737 | 390,013 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 486,813 | 389,089 | 486,813 | 389,089 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 198,993 | 101,534 | 198,993 | 101,534 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 385,083 | 287,359 | 385,083 | 287,359 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 384,159 | 286,435 | 384,159 | 286,435 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 369,891 | 272,167 | 369,891 | 272,167 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,321,039 | 2,223,580 | 23.21 | 22.24 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,430,051 | 1,336,533 | 14.30 | 13.37 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,237,197 | 1,140,038 | 1,237,197 | 1,140,038 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,617,737 | 2,520,013 | 2,617,737 | 2,520,013 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,616,813 | 2,519,089 | 2,616,813 | 2,519,089 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 358,993 | 261,534 | 358,993 | 261,534 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,295,083 | 1,197,359 | 1,295,083 | 1,197,359 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,294,159 | 1,196,435 | 1,294,159 | 1,196,435 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 984,891 | 887,167 | 984,891 | 887,167 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 361,770 | 263,622 | 3,617.70 | 2,636.22 |
| cell | stable | 100 | get | 100 / byte | 1 | 195,025 | 100,818 | 1,950.25 | 1,008.18 |
| cell | stable | 100 | populate | 1 / set | 1 | 364,582 | 266,734 | 364,582 | 266,734 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 386,296 | 288,392 | 386,296 | 288,392 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 362,045 | 263,941 | 362,045 | 263,941 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 363,426 | 265,392 | 363,426 | 265,392 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 381,086 | 283,062 | 381,086 | 283,062 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 356,764 | 258,753 | 356,764 | 258,753 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 357,355 | 259,321 | 357,355 | 259,321 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 671,676 | 573,628 | 67.17 | 57.36 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 393,281 | 299,174 | 39.33 | 29.92 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 549,077 | 451,229 | 549,077 | 451,229 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 830,702 | 732,549 | 830,702 | 732,549 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 829,778 | 731,625 | 829,778 | 731,625 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 360,734 | 262,700 | 360,734 | 262,700 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 547,036 | 448,728 | 547,036 | 448,728 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 546,112 | 447,804 | 546,112 | 447,804 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 531,844 | 433,536 | 531,844 | 433,536 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,924,176 | 2,826,128 | 29.24 | 28.26 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,033,281 | 1,939,174 | 20.33 | 19.39 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,396,315 | 1,298,467 | 1,396,315 | 1,298,467 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,060,702 | 2,962,549 | 3,060,702 | 2,962,549 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,059,778 | 2,961,625 | 3,059,778 | 2,961,625 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 520,734 | 422,700 | 520,734 | 422,700 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,377,036 | 1,278,728 | 1,377,036 | 1,278,728 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,376,112 | 1,277,804 | 1,376,112 | 1,277,804 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 1,066,844 | 968,536 | 1,066,844 | 968,536 |
| deque | retained | 100 | back | 1 / entry | 1 | 107,369 | 13,858 | 107,369 | 13,858 |
| deque | retained | 100 | front | 1 / entry | 1 | 107,343 | 13,832 | 107,343 | 13,832 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 182,980 | 89,469 | 5,718.12 | 2,795.91 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 107,989 | 14,478 | 107,989 | 14,478 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 106,232 | 12,721 | 106,232 | 12,721 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 105,898 | 12,387 | 105,898 | 12,387 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 133,984 | 40,473 | 2,627.14 | 793.59 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 158,913 | 65,402 | 1,589.13 | 654.02 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 133,977 | 40,466 | 2,627 | 793.45 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 158,906 | 65,395 | 1,589.06 | 653.95 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 134,006 | 40,495 | 2,627.57 | 794.02 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 158,935 | 65,424 | 1,589.35 | 654.24 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 106,902 | 13,391 | 106,902 | 13,391 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 123,562 | 30,051 | 3,861.31 | 939.09 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 157,278 | 63,767 | 1,572.78 | 637.67 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 123,055 | 29,544 | 3,845.47 | 923.25 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 113,034 | 19,523 | 3,532.31 | 610.09 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 107,795 | 14,284 | 107,795 | 14,284 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 107,510 | 13,999 | 107,510 | 13,999 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 156,900 | 63,389 | 1,569 | 633.89 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 122,963 | 29,452 | 3,842.59 | 920.38 |
| deque | retained | 100 | len | 1 / call | 1 | 105,905 | 12,394 | 105,905 | 12,394 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 339,377 | 241,876 | 10,605.53 | 7,558.62 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 192,169 | 94,668 | 192,169 | 94,668 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 340,061 | 242,560 | 10,626.91 | 7,580 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 192,319 | 94,818 | 192,319 | 94,818 |
| deque | retained | 100 | populate | 100 / entry | 1 | 706,952 | 609,725 | 7,069.52 | 6,097.25 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 347,664 | 250,194 | 10,864.50 | 7,818.56 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 192,030 | 94,529 | 192,030 | 94,529 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 348,060 | 250,590 | 10,876.88 | 7,830.94 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 192,040 | 94,539 | 192,040 | 94,539 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 107,282 | 13,771 | 107,282 | 13,771 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 113,227 | 19,716 | 3,538.34 | 616.12 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 109,791 | 16,280 | 13,723.88 | 2,035 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 239,621 | 142,120 | 2,396.21 | 1,421.20 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 203,036 | 105,535 | 6,344.88 | 3,297.97 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 191,876 | 94,375 | 191,876 | 94,375 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 187,489 | 93,978 | 187,489 | 93,978 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 107,463 | 13,952 | 107,463 | 13,952 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 359,154 | 265,761 | 11,223.56 | 8,305.03 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 188,351 | 94,840 | 188,351 | 94,840 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 106,232 | 12,721 | 106,232 | 12,721 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 106,018 | 12,507 | 106,018 | 12,507 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,753,356 | 2,659,845 | 550.56 | 531.86 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,398,075 | 5,304,564 | 539.81 | 530.46 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,753,349 | 2,659,838 | 550.56 | 531.86 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,398,068 | 5,304,557 | 539.81 | 530.46 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,753,613 | 2,660,119 | 550.61 | 531.92 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,398,332 | 5,304,838 | 539.83 | 530.48 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 106,902 | 13,391 | 106,902 | 13,391 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 203,924 | 110,413 | 6,372.62 | 3,450.41 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,307,340 | 5,213,829 | 530.73 | 521.38 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 123,055 | 29,544 | 3,845.47 | 923.25 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 193,309 | 99,798 | 6,040.91 | 3,118.69 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 188,157 | 94,646 | 188,157 | 94,646 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 187,872 | 94,361 | 187,872 | 94,361 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,198,062 | 5,104,551 | 519.81 | 510.46 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 203,325 | 109,814 | 6,353.91 | 3,431.69 |
| deque | retained | 10,000 | len | 1 / call | 1 | 106,025 | 12,514 | 106,025 | 12,514 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 501,220 | 403,719 | 15,663.12 | 12,616.22 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 272,289 | 174,788 | 272,289 | 174,788 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 343,253 | 245,752 | 10,726.66 | 7,679.75 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 192,319 | 94,818 | 192,319 | 94,818 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 56,459,366 | 54,512,308 | 5,645.94 | 5,451.23 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 508,160 | 410,659 | 15,880 | 12,833.09 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 362,429 | 264,928 | 362,429 | 264,928 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 508,556 | 411,055 | 15,892.38 | 12,845.47 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 192,040 | 94,539 | 192,040 | 94,539 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 107,282 | 13,771 | 107,282 | 13,771 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 193,502 | 99,991 | 6,046.94 | 3,124.72 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 189,791 | 96,280 | 23,723.88 | 12,035 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 301,014 | 203,513 | 1,175.84 | 794.97 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 206,017 | 108,516 | 6,438.03 | 3,391.12 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 191,876 | 94,375 | 191,876 | 94,375 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 187,489 | 93,978 | 187,489 | 93,978 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 107,463 | 13,952 | 107,463 | 13,952 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,410,014 | 1,316,621 | 44,062.94 | 41,144.41 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 268,713 | 175,202 | 268,713 | 175,202 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 106,232 | 12,721 | 106,232 | 12,721 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 106,018 | 12,507 | 106,018 | 12,507 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,321,482 | 26,227,971 | 526.42 | 524.55 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,613,909 | 52,520,398 | 526.14 | 525.20 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,321,475 | 26,227,964 | 526.42 | 524.55 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,613,902 | 52,520,391 | 526.14 | 525.20 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,321,739 | 26,228,245 | 526.42 | 524.55 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,614,166 | 52,520,672 | 526.14 | 525.21 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 106,902 | 13,391 | 106,902 | 13,391 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 284,286 | 190,775 | 8,883.94 | 5,961.72 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,713,174 | 51,619,663 | 517.13 | 516.20 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 123,055 | 29,544 | 3,845.47 | 923.25 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 273,231 | 179,720 | 8,538.47 | 5,616.25 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 268,519 | 175,008 | 268,519 | 175,008 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 268,234 | 174,723 | 268,234 | 174,723 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,613,896 | 50,520,385 | 506.14 | 505.20 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 283,687 | 190,176 | 8,865.22 | 5,943 |
| deque | retained | 100,000 | len | 1 / call | 1 | 106,025 | 12,514 | 106,025 | 12,514 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 661,642 | 564,141 | 20,676.31 | 17,629.41 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 272,289 | 174,788 | 272,289 | 174,788 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 423,675 | 326,174 | 13,239.84 | 10,192.94 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 192,319 | 94,818 | 192,319 | 94,818 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 595,976,237 | 576,893,829 | 5,959.76 | 5,768.94 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 668,560 | 571,059 | 20,892.50 | 17,845.59 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 352,030 | 254,529 | 352,030 | 254,529 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 588,956 | 491,455 | 18,404.88 | 15,357.97 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 192,040 | 94,539 | 192,040 | 94,539 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 107,282 | 13,771 | 107,282 | 13,771 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 273,424 | 179,913 | 8,544.50 | 5,622.28 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 189,791 | 96,280 | 23,723.88 | 12,035 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 384,390 | 286,889 | 1,501.52 | 1,120.66 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 286,439 | 188,938 | 8,951.22 | 5,904.31 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 191,876 | 94,375 | 191,876 | 94,375 |
| deque | stable | 100 | back | 1 / entry | 1 | 189,541 | 95,455 | 189,541 | 95,455 |
| deque | stable | 100 | front | 1 / entry | 1 | 189,515 | 95,429 | 189,515 | 95,429 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 264,782 | 170,696 | 8,274.44 | 5,334.25 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 190,073 | 95,987 | 190,073 | 95,987 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 188,388 | 94,302 | 188,388 | 94,302 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 188,054 | 93,968 | 188,054 | 93,968 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 221,180 | 127,094 | 4,336.86 | 2,492.04 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 251,117 | 157,031 | 2,511.17 | 1,570.31 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 221,173 | 127,087 | 4,336.73 | 2,491.90 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 251,110 | 157,024 | 2,511.10 | 1,570.24 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 221,198 | 127,103 | 4,337.22 | 2,492.22 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 251,135 | 157,040 | 2,511.35 | 1,570.40 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 188,970 | 94,884 | 188,970 | 94,884 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 208,782 | 114,696 | 6,524.44 | 3,584.25 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 249,482 | 155,396 | 2,494.82 | 1,553.96 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 208,363 | 114,277 | 6,511.34 | 3,571.16 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 196,749 | 102,555 | 6,148.41 | 3,204.84 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 189,775 | 95,689 | 189,775 | 95,689 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 189,487 | 95,515 | 189,487 | 95,515 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 249,104 | 155,018 | 2,491.04 | 1,550.18 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 208,183 | 114,097 | 6,505.72 | 3,565.53 |
| deque | stable | 100 | len | 1 / call | 1 | 188,061 | 93,975 | 188,061 | 93,975 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 498,296 | 400,220 | 15,571.75 | 12,506.88 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 354,248 | 256,172 | 354,248 | 256,172 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 498,980 | 400,904 | 15,593.12 | 12,528.25 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 354,398 | 256,322 | 354,398 | 256,322 |
| deque | stable | 100 | populate | 100 / entry | 1 | 834,251 | 736,449 | 8,342.51 | 7,364.49 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 500,130 | 402,085 | 15,629.06 | 12,565.16 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 353,908 | 255,823 | 353,908 | 255,823 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 500,526 | 402,481 | 15,641.44 | 12,577.53 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 353,918 | 255,833 | 353,918 | 255,833 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 189,350 | 95,264 | 189,350 | 95,264 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 196,942 | 102,748 | 6,154.44 | 3,210.88 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 193,224 | 99,138 | 24,153 | 12,392.25 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 398,292 | 300,216 | 3,982.92 | 3,002.16 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 364,238 | 266,162 | 11,382.44 | 8,317.56 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 353,851 | 255,775 | 353,851 | 255,775 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 189,661 | 95,575 | 189,661 | 95,575 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 189,635 | 95,549 | 189,635 | 95,549 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 357,279 | 263,311 | 11,164.97 | 8,228.47 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 190,347 | 96,261 | 190,347 | 96,261 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 188,388 | 94,302 | 188,388 | 94,302 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 188,174 | 94,088 | 188,174 | 94,088 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,341,800 | 3,247,714 | 668.23 | 649.41 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,412,687 | 6,318,601 | 641.27 | 631.86 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,341,793 | 3,247,707 | 668.22 | 649.41 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,412,680 | 6,318,594 | 641.27 | 631.86 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,342,053 | 3,247,997 | 668.28 | 649.47 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,412,940 | 6,318,884 | 641.29 | 631.89 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 188,970 | 94,884 | 188,970 | 94,884 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 289,056 | 194,970 | 9,033 | 6,092.81 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,321,952 | 6,227,866 | 632.20 | 622.79 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 208,363 | 114,277 | 6,511.34 | 3,571.16 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 278,392 | 184,220 | 8,699.75 | 5,756.88 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 190,049 | 95,963 | 190,049 | 95,963 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 189,884 | 95,789 | 189,884 | 95,789 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,212,674 | 6,118,588 | 621.27 | 611.86 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 288,457 | 194,371 | 9,014.28 | 6,074.09 |
| deque | stable | 10,000 | len | 1 / call | 1 | 188,181 | 94,095 | 188,181 | 94,095 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 660,689 | 562,613 | 20,646.53 | 17,581.66 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 354,368 | 256,292 | 354,368 | 256,292 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 502,394 | 404,318 | 15,699.81 | 12,634.94 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 354,398 | 256,322 | 354,398 | 256,322 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 56,013,795 | 54,054,899 | 5,601.38 | 5,405.49 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 660,499 | 562,423 | 20,640.59 | 17,575.72 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 523,258 | 425,195 | 523,258 | 425,195 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 660,895 | 562,819 | 20,652.97 | 17,588.09 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 353,918 | 255,855 | 353,918 | 255,855 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 189,350 | 95,264 | 189,350 | 95,264 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 278,585 | 184,413 | 8,705.78 | 5,762.91 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 193,449 | 99,249 | 24,181.12 | 12,406.12 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 455,073 | 356,997 | 1,777.63 | 1,394.52 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 366,719 | 268,643 | 11,459.97 | 8,395.09 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 353,851 | 255,775 | 353,851 | 255,775 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 189,661 | 95,575 | 189,661 | 95,575 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 189,635 | 95,549 | 189,635 | 95,549 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 845,499 | 751,531 | 26,421.84 | 23,485.34 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 270,621 | 176,535 | 270,621 | 176,535 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 188,388 | 94,302 | 188,388 | 94,302 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 188,174 | 94,088 | 188,174 | 94,088 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,466,110 | 31,372,024 | 629.31 | 627.43 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,740,977 | 62,646,891 | 627.41 | 626.47 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,466,103 | 31,372,017 | 629.31 | 627.43 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,740,970 | 62,646,884 | 627.41 | 626.47 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,466,363 | 31,372,307 | 629.31 | 627.43 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,741,230 | 62,647,174 | 627.41 | 626.47 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 188,970 | 94,884 | 188,970 | 94,884 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 289,330 | 195,244 | 9,041.56 | 6,101.38 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,840,242 | 61,746,156 | 618.40 | 617.46 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 208,363 | 114,277 | 6,511.34 | 3,571.16 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 277,008 | 182,808 | 8,656.50 | 5,712.75 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 270,323 | 176,237 | 270,323 | 176,237 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 270,158 | 176,063 | 270,158 | 176,063 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,740,964 | 60,646,878 | 607.41 | 606.47 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 288,731 | 194,645 | 9,022.84 | 6,082.66 |
| deque | stable | 100,000 | len | 1 / call | 1 | 188,181 | 94,095 | 188,181 | 94,095 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 741,023 | 642,947 | 23,156.97 | 20,092.09 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 354,368 | 256,292 | 354,368 | 256,292 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 582,728 | 484,652 | 18,210.25 | 15,145.38 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 354,398 | 256,322 | 354,398 | 256,322 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 596,354,007 | 577,155,052 | 5,963.54 | 5,771.55 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 660,811 | 562,735 | 20,650.34 | 17,585.47 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 513,908 | 415,845 | 513,908 | 415,845 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 661,207 | 563,131 | 20,662.72 | 17,597.84 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 353,918 | 255,855 | 353,918 | 255,855 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 189,350 | 95,264 | 189,350 | 95,264 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 277,201 | 183,001 | 8,662.53 | 5,718.78 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 193,449 | 99,249 | 24,181.12 | 12,406.12 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 537,745 | 439,669 | 2,100.57 | 1,717.46 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 447,053 | 348,977 | 13,970.41 | 10,905.53 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 353,851 | 255,775 | 353,851 | 255,775 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 105,950 | 12,439 | 105,950 | 12,439 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 183,288 | 89,777 | 5,727.75 | 2,805.53 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 107,987 | 14,476 | 107,987 | 14,476 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 106,237 | 12,726 | 106,237 | 12,726 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 105,898 | 12,387 | 105,898 | 12,387 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 133,965 | 40,454 | 2,626.76 | 793.22 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 158,845 | 65,334 | 1,588.45 | 653.34 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 133,958 | 40,447 | 2,626.63 | 793.08 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 158,838 | 65,327 | 1,588.38 | 653.27 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 133,980 | 40,469 | 2,627.06 | 793.51 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 158,860 | 65,349 | 1,588.60 | 653.49 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 106,925 | 13,414 | 106,925 | 13,414 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 123,553 | 30,042 | 3,861.03 | 938.81 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 157,042 | 63,531 | 1,570.42 | 635.31 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 122,887 | 29,376 | 3,840.22 | 918 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 113,063 | 19,552 | 3,533.22 | 611 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 107,826 | 14,315 | 107,826 | 14,315 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 107,541 | 14,030 | 107,541 | 14,030 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 156,825 | 63,314 | 1,568.25 | 633.14 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 122,972 | 29,461 | 3,842.88 | 920.66 |
| history-ring | retained | 100 | len | 1 / call | 1 | 105,905 | 12,394 | 105,905 | 12,394 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 106,017 | 12,506 | 106,017 | 12,506 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 106,026 | 12,515 | 106,026 | 12,515 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 656,463 | 559,054 | 6,564.63 | 5,590.54 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 344,162 | 246,635 | 10,755.06 | 7,707.34 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 192,169 | 94,611 | 192,169 | 94,611 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 107,294 | 13,783 | 107,294 | 13,783 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 113,237 | 19,726 | 3,538.66 | 616.44 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 109,800 | 16,289 | 13,725 | 2,036.12 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 106,070 | 12,559 | 106,070 | 12,559 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 359,462 | 266,069 | 11,233.19 | 8,314.66 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 188,349 | 94,838 | 188,349 | 94,838 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 106,237 | 12,726 | 106,237 | 12,726 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 106,018 | 12,507 | 106,018 | 12,507 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,748,387 | 2,654,876 | 549.57 | 530.87 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,388,107 | 5,294,596 | 538.81 | 529.46 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,748,380 | 2,654,869 | 549.57 | 530.87 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,388,100 | 5,294,589 | 538.81 | 529.46 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,748,637 | 2,655,143 | 549.62 | 530.92 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,388,357 | 5,294,863 | 538.84 | 529.49 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 106,925 | 13,414 | 106,925 | 13,414 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 203,915 | 110,404 | 6,372.34 | 3,450.12 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,297,204 | 5,203,693 | 529.72 | 520.37 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 122,887 | 29,376 | 3,840.22 | 918 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 193,338 | 99,827 | 6,041.81 | 3,119.59 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 188,188 | 94,677 | 188,188 | 94,677 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 187,903 | 94,392 | 187,903 | 94,392 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,188,087 | 5,094,576 | 518.81 | 509.46 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 203,334 | 109,823 | 6,354.19 | 3,431.97 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 106,025 | 12,514 | 106,025 | 12,514 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 106,017 | 12,506 | 106,017 | 12,506 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 106,026 | 12,515 | 106,026 | 12,515 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 50,823,762 | 48,875,516 | 5,082.38 | 4,887.55 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 507,706 | 410,293 | 15,865.81 | 12,821.66 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 362,525 | 264,967 | 362,525 | 264,967 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 107,294 | 13,783 | 107,294 | 13,783 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 193,512 | 100,001 | 6,047.25 | 3,125.03 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 189,800 | 96,289 | 23,725 | 12,036.12 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 106,070 | 12,559 | 106,070 | 12,559 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,410,322 | 1,316,929 | 44,072.56 | 41,154.03 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 268,711 | 175,200 | 268,711 | 175,200 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 106,237 | 12,726 | 106,237 | 12,726 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 106,018 | 12,507 | 106,018 | 12,507 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,271,513 | 26,178,002 | 525.42 | 523.55 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,513,941 | 52,420,430 | 525.14 | 524.20 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,271,506 | 26,177,995 | 525.42 | 523.55 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,513,934 | 52,420,423 | 525.14 | 524.20 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,271,763 | 26,178,269 | 525.42 | 523.55 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,514,191 | 52,420,697 | 525.14 | 524.21 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 106,925 | 13,414 | 106,925 | 13,414 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 284,277 | 190,766 | 8,883.66 | 5,961.44 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,613,038 | 51,519,527 | 516.13 | 515.20 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 122,887 | 29,376 | 3,840.22 | 918 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 273,259 | 179,748 | 8,539.34 | 5,617.12 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 268,550 | 175,039 | 268,550 | 175,039 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 268,265 | 174,754 | 268,265 | 174,754 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,513,921 | 50,420,410 | 505.14 | 504.20 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 283,696 | 190,185 | 8,865.50 | 5,943.28 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 106,025 | 12,514 | 106,025 | 12,514 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 106,017 | 12,506 | 106,017 | 12,506 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 106,026 | 12,515 | 106,026 | 12,515 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 539,561,974 | 520,469,226 | 5,395.62 | 5,204.69 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 668,528 | 571,115 | 20,891.50 | 17,847.34 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 352,169 | 254,611 | 352,169 | 254,611 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 107,294 | 13,783 | 107,294 | 13,783 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 273,433 | 179,922 | 8,544.78 | 5,622.56 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 189,800 | 96,289 | 23,725 | 12,036.12 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 188,106 | 94,020 | 188,106 | 94,020 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 265,090 | 171,004 | 8,284.06 | 5,343.88 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 190,071 | 95,985 | 190,071 | 95,985 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 188,393 | 94,307 | 188,393 | 94,307 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 188,054 | 93,968 | 188,054 | 93,968 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 221,161 | 127,075 | 4,336.49 | 2,491.67 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 251,049 | 156,963 | 2,510.49 | 1,569.63 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 221,154 | 127,068 | 4,336.35 | 2,491.53 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 251,042 | 156,956 | 2,510.42 | 1,569.56 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 221,172 | 127,077 | 4,336.71 | 2,491.71 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 251,060 | 156,965 | 2,510.60 | 1,569.65 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 188,993 | 94,907 | 188,993 | 94,907 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 208,773 | 114,687 | 6,524.16 | 3,583.97 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 249,246 | 155,160 | 2,492.46 | 1,551.60 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 208,195 | 114,109 | 6,506.09 | 3,565.91 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 196,778 | 102,584 | 6,149.31 | 3,205.75 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 189,806 | 95,720 | 189,806 | 95,720 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 189,518 | 95,546 | 189,518 | 95,546 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 249,029 | 154,943 | 2,490.29 | 1,549.43 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 208,192 | 114,106 | 6,506 | 3,565.81 |
| history-ring | stable | 100 | len | 1 / call | 1 | 188,061 | 93,975 | 188,061 | 93,975 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 188,173 | 94,087 | 188,173 | 94,087 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 188,182 | 94,096 | 188,182 | 94,096 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 783,684 | 685,700 | 7,836.84 | 6,857 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 496,725 | 398,623 | 15,522.66 | 12,456.97 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 354,051 | 255,918 | 354,051 | 255,918 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 189,362 | 95,276 | 189,362 | 95,276 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 196,952 | 102,758 | 6,154.75 | 3,211.19 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 193,233 | 99,147 | 24,154.12 | 12,393.38 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 188,226 | 94,140 | 188,226 | 94,140 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 357,587 | 263,619 | 11,174.59 | 8,238.09 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 190,345 | 96,259 | 190,345 | 96,259 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 188,393 | 94,307 | 188,393 | 94,307 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 188,174 | 94,088 | 188,174 | 94,088 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,336,831 | 3,242,745 | 667.23 | 648.42 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,402,719 | 6,308,633 | 640.27 | 630.86 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,336,824 | 3,242,738 | 667.23 | 648.42 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,402,712 | 6,308,626 | 640.27 | 630.86 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,337,077 | 3,243,021 | 667.28 | 648.47 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,402,965 | 6,308,909 | 640.30 | 630.89 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 188,993 | 94,907 | 188,993 | 94,907 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 289,047 | 194,961 | 9,032.72 | 6,092.53 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,311,816 | 6,217,730 | 631.18 | 621.77 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 208,195 | 114,109 | 6,506.09 | 3,565.91 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 278,421 | 184,249 | 8,700.66 | 5,757.78 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 190,080 | 95,994 | 190,080 | 95,994 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 189,915 | 95,820 | 189,915 | 95,820 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,202,699 | 6,108,613 | 620.27 | 610.86 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 288,466 | 194,380 | 9,014.56 | 6,074.38 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 188,181 | 94,095 | 188,181 | 94,095 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 188,173 | 94,087 | 188,173 | 94,087 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 188,182 | 94,096 | 188,182 | 94,096 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 50,378,022 | 48,417,938 | 5,037.80 | 4,841.79 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 659,490 | 561,502 | 20,609.06 | 17,546.94 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 523,358 | 425,225 | 523,358 | 425,225 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 189,362 | 95,276 | 189,362 | 95,276 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 278,595 | 184,423 | 8,706.09 | 5,763.22 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 193,458 | 99,258 | 24,182.25 | 12,407.25 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 188,226 | 94,140 | 188,226 | 94,140 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 845,807 | 751,839 | 26,431.47 | 23,494.97 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 270,619 | 176,533 | 270,619 | 176,533 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 188,393 | 94,307 | 188,393 | 94,307 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 188,174 | 94,088 | 188,174 | 94,088 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,416,141 | 31,322,055 | 628.31 | 626.43 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,641,009 | 62,546,923 | 626.41 | 625.47 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,416,134 | 31,322,048 | 628.31 | 626.43 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,641,002 | 62,546,916 | 626.41 | 625.47 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,416,387 | 31,322,331 | 628.32 | 626.43 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,641,255 | 62,547,199 | 626.41 | 625.47 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 188,993 | 94,907 | 188,993 | 94,907 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 289,321 | 195,235 | 9,041.28 | 6,101.09 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,740,106 | 61,646,020 | 617.40 | 616.46 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 208,195 | 114,109 | 6,506.09 | 3,565.91 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 277,036 | 182,836 | 8,657.38 | 5,713.62 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 270,354 | 176,268 | 270,354 | 176,268 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 270,189 | 176,094 | 270,189 | 176,094 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,640,989 | 60,546,903 | 606.41 | 605.47 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 288,740 | 194,654 | 9,023.12 | 6,082.94 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 188,181 | 94,095 | 188,181 | 94,095 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 188,173 | 94,087 | 188,173 | 94,087 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 188,182 | 94,096 | 188,182 | 94,096 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 539,936,547 | 520,727,252 | 5,399.37 | 5,207.27 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 740,136 | 642,148 | 23,129.25 | 20,067.12 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 514,051 | 415,918 | 514,051 | 415,918 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 189,362 | 95,276 | 189,362 | 95,276 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 277,210 | 183,010 | 8,662.81 | 5,719.06 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 193,458 | 99,258 | 24,182.25 | 12,407.25 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 137,733 | 44,222 | 137,733 | 44,222 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 262,514 | 168,167 | 2,625.14 | 1,681.67 |
| map | retained | 100 | any_first | 1 / entries | 1 | 137,762 | 44,251 | 137,762 | 44,251 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 263,435 | 169,088 | 2,634.35 | 1,690.88 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 10,372,043 | 10,274,623 | 103,720.43 | 102,746.23 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 3,762,047 | 3,664,627 | 117,563.97 | 114,519.59 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 172,876 | 79,365 | 6,915.04 | 3,174.60 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 115,466 | 21,955 | 115,466 | 21,955 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 119,129 | 25,618 | 119,129 | 25,618 |
| map | retained | 100 | copied | 100 / entries | 1 | 8,969,802 | 8,869,273 | 89,698.02 | 88,692.73 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 8,999,222 | 8,900,717 | 89,992.22 | 89,007.17 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 148,895 | 55,384 | 5,955.80 | 2,215.36 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 166,816 | 73,305 | 6,672.64 | 2,932.20 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 254,388 | 156,968 | 254,388 | 156,968 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 135,235 | 37,815 | 135,235 | 37,815 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 2,470,910 | 2,372,560 | 77,215.94 | 74,142.50 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 2,461,822 | 2,364,402 | 76,931.94 | 73,887.56 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 2,851,940 | 2,754,520 | 89,123.12 | 86,078.75 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 4,407,308 | 4,307,069 | 44,073.08 | 43,070.69 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 4,357,420 | 4,259,205 | 43,574.20 | 42,592.05 |
| map | retained | 100 | find_first | 1 / entries | 1 | 137,752 | 44,241 | 137,752 | 44,241 |
| map | retained | 100 | find_last | 100 / entries | 1 | 263,171 | 168,824 | 2,631.71 | 1,688.24 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 193,466 | 99,955 | 3,793.45 | 1,959.90 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 263,318 | 168,971 | 2,633.18 | 1,689.71 |
| map | retained | 100 | first | 1 / calls | 1 | 138,252 | 44,741 | 138,252 | 44,741 |
| map | retained | 100 | fold | 100 / entries | 1 | 271,342 | 176,995 | 2,713.42 | 1,769.95 |
| map | retained | 100 | for_each | 100 / entries | 1 | 263,502 | 169,155 | 2,635.02 | 1,691.55 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 8,256,046 | 8,155,791 | 82,560.46 | 81,557.91 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 514,449 | 420,102 | 16,076.53 | 13,128.19 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 120,230 | 26,719 | 120,230 | 26,719 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 120,082 | 26,571 | 120,082 | 26,571 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 119,038 | 25,527 | 119,038 | 25,527 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 119,184 | 25,673 | 119,184 | 25,673 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 248,996 | 151,576 | 248,996 | 151,576 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 255,977 | 158,557 | 255,977 | 158,557 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 106,077 | 12,566 | 106,077 | 12,566 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 166,983 | 73,472 | 6,679.32 | 2,938.88 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 265,260 | 170,913 | 2,652.60 | 1,709.13 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 167,650 | 74,139 | 5,239.06 | 2,316.84 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 168,560 | 75,049 | 5,267.50 | 2,345.28 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 264,621 | 170,274 | 2,646.21 | 1,702.74 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 171,977 | 78,466 | 5,374.28 | 2,452.06 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 198,819 | 105,308 | 1,988.19 | 1,053.08 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 146,329 | 52,818 | 4,572.78 | 1,650.56 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 151,254 | 57,743 | 6,050.16 | 2,309.72 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 149,980 | 56,469 | 5,999.20 | 2,258.76 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 200,178 | 106,667 | 2,001.78 | 1,066.67 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 151,138 | 57,627 | 4,723.06 | 1,800.84 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 149,924 | 56,413 | 5,996.96 | 2,256.52 |
| map | retained | 100 | last | 1 / calls | 1 | 140,043 | 46,532 | 140,043 | 46,532 |
| map | retained | 100 | len | 1 / calls | 1 | 106,075 | 12,564 | 106,075 | 12,564 |
| map | retained | 100 | new | 1 / calls | 1 | 265,991 | 166,699 | 265,991 | 166,699 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 300,224 | 202,804 | 300,224 | 202,804 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 289,034 | 191,614 | 289,034 | 191,614 |
| map | retained | 100 | populate | 100 / entry | 1 | 7,765,913 | 7,667,861 | 77,659.13 | 76,678.61 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 248,302 | 150,882 | 248,302 | 150,882 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 255,283 | 157,863 | 255,283 | 157,863 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 189,191 | 95,680 | 7,567.64 | 3,827.20 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 185,608 | 92,097 | 7,424.32 | 3,683.88 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 151,525 | 58,014 | 6,061 | 2,320.56 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 149,750 | 56,239 | 5,990 | 2,249.56 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 185,565 | 92,054 | 7,422.60 | 3,682.16 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 182,106 | 88,595 | 7,284.24 | 3,543.80 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 381,816 | 284,396 | 381,816 | 284,396 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 135,227 | 37,807 | 135,227 | 37,807 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 254,333 | 156,913 | 254,333 | 156,913 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 135,172 | 37,752 | 135,172 | 37,752 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 8,110,226 | 8,012,806 | 81,102.26 | 80,128.06 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 1,997,313 | 1,899,893 | 62,416.03 | 59,371.66 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 148,467 | 54,956 | 4,639.59 | 1,717.38 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 168,332 | 74,821 | 5,260.38 | 2,338.16 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 147,981 | 54,470 | 4,624.41 | 1,702.19 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 147,971 | 54,460 | 4,624.09 | 1,701.88 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 167,438 | 73,927 | 5,232.44 | 2,310.22 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 167,301 | 73,790 | 5,228.16 | 2,305.94 |
| map | retained | 100 | storage | 1 / calls | 1 | 104,590 | 11,079 | 104,590 | 11,079 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 250,428 | 153,008 | 250,428 | 153,008 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 255,984 | 158,564 | 255,984 | 158,564 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 382,597 | 285,177 | 382,597 | 285,177 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 135,231 | 37,811 | 135,231 | 37,811 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 383,236 | 285,816 | 383,236 | 285,816 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 135,224 | 37,804 | 135,224 | 37,804 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 2,847,565 | 2,750,145 | 88,986.41 | 85,942.03 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 363,408 | 269,061 | 3,634.08 | 2,690.61 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 199,294 | 105,783 | 6,227.94 | 3,305.72 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 148,416 | 54,905 | 5,936.64 | 2,196.20 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 166,490 | 72,979 | 6,659.60 | 2,919.16 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 254,380 | 156,960 | 254,380 | 156,960 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 278,541 | 181,121 | 278,541 | 181,121 |
| map | retained | 100 | values_full | 100 / entries | 1 | 264,326 | 169,979 | 2,643.26 | 1,699.79 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 167,056 | 73,545 | 5,220.50 | 2,298.28 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 166,343 | 72,832 | 6,653.72 | 2,913.28 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 243,279 | 149,768 | 243,279 | 149,768 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 19,403,658 | 19,303,057 | 1,940.37 | 1,930.31 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 243,308 | 149,797 | 243,308 | 149,797 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 19,493,679 | 19,393,078 | 1,949.37 | 1,939.31 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 1,928,476,046 | 1,927,501,846 | 192,847.60 | 192,750.18 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 7,736,407 | 7,638,987 | 241,762.72 | 238,718.34 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 703,272 | 609,761 | 21,977.25 | 19,055.03 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 367,341 | 273,834 | 367,341 | 273,834 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 367,055 | 273,548 | 367,055 | 273,548 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 1,491,175,236 | 1,491,066,855 | 149,117.52 | 149,106.69 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 1,442,328,309 | 1,441,263,019 | 144,232.83 | 144,126.30 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 508,084 | 414,573 | 15,877.62 | 12,955.41 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 696,895 | 603,384 | 21,777.97 | 18,855.75 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 765,558 | 668,138 | 765,558 | 668,138 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 410,024 | 312,604 | 410,024 | 312,604 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 6,135,834 | 6,034,791 | 191,744.81 | 188,587.22 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,803,636 | 4,706,216 | 150,113.62 | 147,069.25 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 5,160,209 | 5,061,840 | 161,256.53 | 158,182.50 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 713,060,642 | 712,952,520 | 71,306.06 | 71,295.25 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 698,543,867 | 697,500,761 | 69,854.39 | 69,750.08 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 243,298 | 149,787 | 243,298 | 149,787 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 19,483,515 | 19,382,914 | 1,948.35 | 1,938.29 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 10,343,064 | 10,243,169 | 2,068.20 | 2,048.22 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 19,483,662 | 19,383,061 | 1,948.37 | 1,938.31 |
| map | retained | 10,000 | first | 1 / calls | 1 | 243,798 | 150,287 | 243,798 | 150,287 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 20,303,477 | 20,202,876 | 2,030.35 | 2,020.29 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 19,572,937 | 19,472,336 | 1,957.29 | 1,947.23 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 1,452,791,891 | 1,452,684,282 | 145,279.19 | 145,268.43 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 2,259,937 | 2,162,737 | 70,623.03 | 67,585.53 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 451,714 | 358,203 | 451,714 | 358,203 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 451,812 | 358,305 | 451,812 | 358,305 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 366,962 | 273,455 | 366,962 | 273,455 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 366,862 | 273,351 | 366,862 | 273,351 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 762,571 | 665,151 | 762,571 | 665,151 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 970,831 | 873,411 | 970,831 | 873,411 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 106,086 | 12,575 | 106,086 | 12,575 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 697,118 | 603,607 | 21,784.94 | 18,862.72 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 19,693,495 | 19,592,894 | 1,969.35 | 1,959.29 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 445,259 | 351,748 | 13,914.34 | 10,992.12 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 679,417 | 585,906 | 21,231.78 | 18,309.56 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 19,746,300 | 19,645,653 | 1,974.63 | 1,964.57 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 682,728 | 589,217 | 21,335.25 | 18,413.03 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 12,065,276 | 11,965,236 | 1,206.53 | 1,196.52 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 341,232 | 247,721 | 10,663.50 | 7,741.28 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 508,279 | 414,772 | 15,883.72 | 12,961.62 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 508,582 | 415,075 | 15,893.19 | 12,971.09 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 12,343,669 | 12,243,643 | 1,234.37 | 1,224.36 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 501,852 | 408,341 | 15,682.88 | 12,760.66 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 509,430 | 415,919 | 15,919.69 | 12,997.47 |
| map | retained | 10,000 | last | 1 / calls | 1 | 496,729 | 403,218 | 496,729 | 403,218 |
| map | retained | 10,000 | len | 1 / calls | 1 | 106,084 | 12,573 | 106,084 | 12,573 |
| map | retained | 10,000 | new | 1 / calls | 1 | 265,989 | 166,690 | 265,989 | 166,690 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 524,252 | 426,832 | 524,252 | 426,832 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 1,021,587 | 924,167 | 1,021,587 | 924,167 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 1,315,669,101 | 1,313,552,827 | 131,566.91 | 131,355.28 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 761,877 | 664,457 | 761,877 | 664,457 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 970,137 | 872,717 | 970,137 | 872,717 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 726,273 | 632,766 | 22,696.03 | 19,773.94 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 736,679 | 643,168 | 23,021.22 | 20,099 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 508,587 | 415,080 | 15,893.34 | 12,971.25 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 507,974 | 414,467 | 15,874.19 | 12,952.09 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 721,889 | 628,382 | 22,559.03 | 19,636.94 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 731,224 | 637,717 | 22,850.75 | 19,928.66 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 996,058 | 898,638 | 996,058 | 898,638 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 410,305 | 312,885 | 410,305 | 312,885 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 765,503 | 668,083 | 765,503 | 668,083 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 409,961 | 312,541 | 409,961 | 312,541 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 1,390,396,302 | 1,389,389,799 | 139,039.63 | 138,938.98 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 4,363,433 | 4,266,013 | 136,357.28 | 133,312.91 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 496,021 | 402,510 | 15,500.66 | 12,578.44 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 677,253 | 583,742 | 21,164.16 | 18,241.94 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 495,535 | 402,024 | 15,485.47 | 12,563.25 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 495,525 | 402,014 | 15,485.16 | 12,562.94 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 678,295 | 584,784 | 21,196.72 | 18,274.50 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 676,222 | 582,711 | 21,131.94 | 18,209.72 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 104,590 | 11,079 | 104,590 | 11,079 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 764,004 | 666,584 | 764,004 | 666,584 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 970,839 | 873,419 | 970,839 | 873,419 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 998,262 | 900,842 | 998,262 | 900,842 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 410,369 | 312,949 | 410,369 | 312,949 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 997,479 | 900,059 | 997,479 | 900,059 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 410,303 | 312,883 | 410,303 | 312,883 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 5,180,688 | 5,082,319 | 161,896.50 | 158,822.47 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 29,473,843 | 29,373,242 | 2,947.38 | 2,937.32 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 476,903 | 383,392 | 14,903.22 | 11,981 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 507,576 | 414,065 | 15,861.75 | 12,939.53 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 696,342 | 602,831 | 21,760.69 | 18,838.47 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 765,550 | 668,130 | 765,550 | 668,130 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 1,025,404 | 927,984 | 1,025,404 | 927,984 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 19,643,061 | 19,542,460 | 1,964.31 | 1,954.25 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 444,665 | 351,154 | 13,895.78 | 10,973.56 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 696,405 | 602,894 | 21,762.66 | 18,840.44 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 419,434 | 325,684 | 419,434 | 325,684 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 181,150,783 | 181,050,572 | 1,811.51 | 1,810.51 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 419,463 | 325,713 | 419,463 | 325,713 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 182,050,804 | 181,950,593 | 1,820.51 | 1,819.51 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 25,076,030,377 | 25,066,447,499 | 250,760.30 | 250,664.47 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 10,299,979 | 10,202,320 | 321,874.34 | 318,822.50 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 1,380,291 | 1,286,427 | 43,134.09 | 40,200.84 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 538,633 | 444,786 | 538,633 | 444,786 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 694,337 | 600,490 | 694,337 | 600,490 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 17,051,705,431 | 17,051,596,050 | 170,517.05 | 170,515.96 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 16,520,435,611 | 16,510,008,959 | 165,204.36 | 165,100.09 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 1,018,024 | 924,160 | 31,813.25 | 28,880 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 1,373,702 | 1,279,838 | 42,928.19 | 39,994.94 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 964,378 | 866,719 | 964,378 | 866,719 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 745,114 | 647,455 | 745,114 | 647,455 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 14,238,921 | 14,136,353 | 444,966.28 | 441,761.03 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,288,082 | 5,190,309 | 165,252.56 | 162,197.16 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 6,636,445 | 6,537,723 | 207,388.91 | 204,303.84 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 8,351,590,302 | 8,351,481,911 | 83,515.90 | 83,514.82 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 8,369,996,614 | 8,359,777,472 | 83,699.97 | 83,597.77 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 419,453 | 325,703 | 419,453 | 325,703 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 181,950,640 | 181,850,429 | 1,819.51 | 1,818.50 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 94,689,546 | 94,588,468 | 1,893.75 | 1,891.73 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 181,950,787 | 181,850,576 | 1,819.51 | 1,818.51 |
| map | retained | 100,000 | first | 1 / calls | 1 | 419,953 | 326,203 | 419,953 | 326,203 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 190,150,836 | 190,050,511 | 1,901.51 | 1,900.51 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 182,850,296 | 182,749,971 | 1,828.50 | 1,827.50 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 16,847,264,470 | 16,847,156,744 | 168,472.64 | 168,471.57 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 7,428,968 | 7,330,579 | 232,155.25 | 229,080.59 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 624,186 | 530,436 | 624,186 | 530,436 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 624,503 | 530,656 | 624,503 | 530,656 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 694,242 | 600,395 | 694,242 | 600,395 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 693,923 | 600,173 | 693,923 | 600,173 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 958,410 | 860,751 | 958,410 | 860,751 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 1,190,443 | 1,092,784 | 1,190,443 | 1,092,784 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 106,086 | 12,575 | 106,086 | 12,575 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 1,373,925 | 1,280,061 | 42,935.16 | 40,001.91 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 184,050,854 | 183,950,529 | 1,840.51 | 1,839.51 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 774,284 | 680,420 | 24,196.38 | 21,263.12 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 1,113,025 | 1,019,161 | 34,782.03 | 31,848.78 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 188,908,499 | 188,808,232 | 1,889.08 | 1,888.08 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 1,179,142 | 1,085,278 | 36,848.19 | 33,914.94 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 111,500,515 | 111,400,545 | 1,115.01 | 1,114.01 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 591,196 | 497,332 | 18,474.88 | 15,541.62 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 1,017,712 | 923,865 | 31,803.50 | 28,870.78 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 1,016,754 | 922,907 | 31,773.56 | 28,840.84 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 116,837,174 | 116,736,575 | 1,168.37 | 1,167.37 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 915,005 | 821,141 | 28,593.91 | 25,660.66 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 1,019,370 | 925,506 | 31,855.31 | 28,922.06 |
| map | retained | 100,000 | last | 1 / calls | 1 | 823,697 | 729,947 | 823,697 | 729,947 |
| map | retained | 100,000 | len | 1 / calls | 1 | 106,084 | 12,573 | 106,084 | 12,573 |
| map | retained | 100,000 | new | 1 / calls | 1 | 265,989 | 166,690 | 265,989 | 166,690 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 803,217 | 705,558 | 803,217 | 705,558 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 1,442,213 | 1,344,554 | 1,442,213 | 1,344,554 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 17,076,024,232 | 17,055,147,680 | 170,760.24 | 170,551.48 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 957,941 | 860,168 | 957,941 | 860,168 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 1,189,974 | 1,092,201 | 1,189,974 | 1,092,201 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 1,420,715 | 1,326,868 | 44,397.34 | 41,464.62 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 1,441,008 | 1,347,144 | 45,031.50 | 42,098.25 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 1,018,066 | 924,219 | 31,814.56 | 28,881.84 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 1,016,598 | 922,751 | 31,768.69 | 28,835.97 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 1,416,596 | 1,322,749 | 44,268.62 | 41,335.91 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 1,434,013 | 1,340,166 | 44,812.91 | 41,880.19 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 1,222,573 | 1,124,914 | 1,222,573 | 1,124,914 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 745,106 | 647,447 | 745,106 | 647,447 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 964,323 | 866,664 | 964,323 | 866,664 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 745,051 | 647,392 | 745,051 | 647,392 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 16,881,612,140 | 16,871,713,757 | 168,816.12 | 168,717.14 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 5,513,637 | 5,415,864 | 172,301.16 | 169,245.75 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 846,019 | 752,155 | 26,438.09 | 23,504.84 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 1,112,525 | 1,018,661 | 34,766.41 | 31,833.16 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 845,533 | 751,669 | 26,422.91 | 23,489.66 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 845,523 | 751,659 | 26,422.59 | 23,489.34 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 1,111,903 | 1,018,039 | 34,746.97 | 31,813.72 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 1,111,494 | 1,017,630 | 34,734.19 | 31,800.94 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 104,590 | 11,079 | 104,590 | 11,079 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 960,432 | 862,773 | 960,432 | 862,773 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 1,190,452 | 1,092,793 | 1,190,452 | 1,092,793 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 1,226,331 | 1,128,571 | 1,226,331 | 1,128,571 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 745,681 | 647,921 | 745,681 | 647,921 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 1,224,583 | 1,126,924 | 1,224,583 | 1,126,924 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 745,105 | 647,446 | 745,105 | 647,446 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 6,646,229 | 6,547,507 | 207,694.66 | 204,609.59 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 281,851,202 | 281,750,877 | 2,818.51 | 2,817.51 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 805,928 | 712,064 | 25,185.25 | 22,252 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 1,017,516 | 923,652 | 31,797.38 | 28,864.12 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 1,373,383 | 1,279,519 | 42,918.22 | 39,984.97 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 964,370 | 866,711 | 964,370 | 866,711 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 1,254,608 | 1,156,949 | 1,254,608 | 1,156,949 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 183,550,420 | 183,450,095 | 1,835.50 | 1,834.50 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 773,690 | 679,826 | 24,177.81 | 21,244.56 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 1,373,212 | 1,279,348 | 42,912.88 | 39,979.62 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 223,764 | 129,647 | 223,764 | 129,647 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 350,497 | 255,544 | 3,504.97 | 2,555.44 |
| map | stable | 100 | any_first | 1 / entries | 1 | 223,793 | 129,676 | 223,793 | 129,676 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 351,418 | 256,465 | 3,514.18 | 2,564.65 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 10,753,249 | 10,655,281 | 107,532.49 | 106,552.81 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 3,995,612 | 3,897,644 | 124,862.88 | 121,801.38 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 259,169 | 164,938 | 10,366.76 | 6,597.52 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 201,664 | 107,547 | 201,664 | 107,547 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 205,327 | 111,210 | 205,327 | 111,210 |
| map | stable | 100 | copied | 100 / entries | 1 | 9,005,508 | 8,904,365 | 90,055.08 | 89,043.65 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 8,965,802 | 8,866,583 | 89,658.02 | 88,665.83 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 235,472 | 141,241 | 9,418.88 | 5,649.64 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 252,737 | 158,506 | 10,109.48 | 6,340.24 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 419,295 | 321,327 | 419,295 | 321,327 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 220,910 | 122,942 | 220,910 | 122,942 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 2,683,800 | 2,584,839 | 83,868.75 | 80,776.22 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 2,667,845 | 2,569,877 | 83,370.16 | 80,308.66 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 3,041,351 | 2,943,383 | 95,042.22 | 91,980.72 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 4,363,603 | 4,262,739 | 43,636.03 | 42,627.39 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 4,301,405 | 4,202,465 | 43,014.05 | 42,024.65 |
| map | stable | 100 | find_first | 1 / entries | 1 | 223,783 | 129,666 | 223,783 | 129,666 |
| map | stable | 100 | find_last | 100 / entries | 1 | 351,154 | 256,201 | 3,511.54 | 2,562.01 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 280,473 | 186,356 | 5,499.47 | 3,654.04 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 351,301 | 256,348 | 3,513.01 | 2,563.48 |
| map | stable | 100 | first | 1 / calls | 1 | 224,283 | 130,166 | 224,283 | 130,166 |
| map | stable | 100 | fold | 100 / entries | 1 | 359,439 | 264,372 | 3,594.39 | 2,643.72 |
| map | stable | 100 | for_each | 100 / entries | 1 | 351,599 | 256,532 | 3,515.99 | 2,565.32 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 8,169,695 | 8,068,710 | 81,696.95 | 80,687.10 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 690,179 | 595,112 | 21,568.09 | 18,597.25 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 206,194 | 112,077 | 206,194 | 112,077 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 206,280 | 112,163 | 206,280 | 112,163 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 205,236 | 111,119 | 205,236 | 111,119 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 205,148 | 111,031 | 205,148 | 111,031 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 414,741 | 316,773 | 414,741 | 316,773 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 420,566 | 322,598 | 420,566 | 322,598 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 188,115 | 94,134 | 188,115 | 94,134 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 252,904 | 158,673 | 10,116.16 | 6,346.92 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 353,357 | 258,290 | 3,533.57 | 2,582.90 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 254,283 | 160,052 | 7,946.34 | 5,001.62 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 254,708 | 160,477 | 7,959.62 | 5,014.91 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 352,049 | 256,982 | 3,520.49 | 2,569.82 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 257,627 | 163,396 | 8,050.84 | 5,106.12 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 287,920 | 193,689 | 2,879.20 | 1,936.89 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 233,387 | 139,156 | 7,293.34 | 4,348.62 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 237,991 | 143,760 | 9,519.64 | 5,750.40 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 236,787 | 142,556 | 9,471.48 | 5,702.24 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 288,061 | 193,830 | 2,880.61 | 1,938.30 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 236,978 | 142,747 | 7,405.56 | 4,460.84 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 236,501 | 142,270 | 9,460.04 | 5,690.80 |
| map | stable | 100 | last | 1 / calls | 1 | 225,555 | 131,438 | 225,555 | 131,438 |
| map | stable | 100 | len | 1 / calls | 1 | 188,113 | 94,132 | 188,113 | 94,132 |
| map | stable | 100 | new | 1 / calls | 1 | 425,045 | 325,051 | 425,045 | 325,051 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 466,186 | 368,218 | 466,186 | 368,218 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 456,923 | 358,955 | 456,923 | 358,955 |
| map | stable | 100 | populate | 100 / entry | 1 | 7,941,652 | 7,843,140 | 79,416.52 | 78,431.40 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 414,161 | 316,079 | 414,161 | 316,079 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 419,986 | 321,904 | 419,986 | 321,904 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 279,280 | 185,049 | 11,171.20 | 7,401.96 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 275,537 | 181,306 | 11,021.48 | 7,252.24 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 238,223 | 143,992 | 9,528.92 | 5,759.68 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 236,518 | 142,287 | 9,460.72 | 5,691.48 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 275,586 | 181,355 | 11,023.44 | 7,254.20 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 272,317 | 178,086 | 10,892.68 | 7,123.44 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 548,577 | 450,609 | 548,577 | 450,609 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 220,902 | 122,934 | 220,902 | 122,934 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 419,240 | 321,272 | 419,240 | 321,272 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 220,847 | 122,879 | 220,847 | 122,879 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 8,383,493 | 8,285,411 | 83,834.93 | 82,854.11 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 2,154,539 | 2,056,457 | 67,329.34 | 64,264.28 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 235,001 | 140,770 | 7,343.78 | 4,399.06 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 254,476 | 160,245 | 7,952.38 | 5,007.66 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 234,515 | 140,284 | 7,328.59 | 4,383.88 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 234,505 | 140,274 | 7,328.28 | 4,383.56 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 253,586 | 159,355 | 7,924.56 | 4,979.84 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 253,445 | 159,214 | 7,920.16 | 4,975.44 |
| map | stable | 100 | storage | 1 / calls | 1 | 186,742 | 92,647 | 186,742 | 92,647 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 416,285 | 318,317 | 416,285 | 318,317 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 420,573 | 322,605 | 420,573 | 322,605 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 552,988 | 455,020 | 552,988 | 455,020 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 221,140 | 123,172 | 221,140 | 123,172 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 550,931 | 452,963 | 550,931 | 452,963 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 220,899 | 122,931 | 220,899 | 122,931 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 3,038,085 | 2,940,117 | 94,940.16 | 91,878.66 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 451,505 | 356,438 | 4,515.05 | 3,564.38 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 285,927 | 191,696 | 8,935.22 | 5,990.50 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 234,993 | 140,762 | 9,399.72 | 5,630.48 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 252,667 | 158,436 | 10,106.68 | 6,337.44 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 419,287 | 321,319 | 419,287 | 321,319 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 445,045 | 347,077 | 445,045 | 347,077 |
| map | stable | 100 | values_full | 100 / entries | 1 | 352,423 | 257,356 | 3,524.23 | 2,573.56 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 253,689 | 159,458 | 7,927.78 | 4,983.06 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 252,264 | 158,033 | 10,090.56 | 6,321.32 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 329,761 | 235,644 | 329,761 | 235,644 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 19,688,322 | 19,586,872 | 1,968.83 | 1,958.69 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 329,790 | 235,673 | 329,790 | 235,673 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 19,778,343 | 19,676,893 | 1,977.83 | 1,967.69 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 1,970,810,228 | 1,969,829,511 | 197,081.02 | 196,982.95 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 8,034,282 | 7,936,303 | 251,071.31 | 248,009.47 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 709,952 | 615,721 | 22,186 | 19,241.28 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 454,006 | 359,809 | 454,006 | 359,809 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 453,720 | 359,523 | 453,720 | 359,523 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 1,511,643,925 | 1,511,535,959 | 151,164.39 | 151,153.60 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 1,469,815,051 | 1,468,747,104 | 146,981.51 | 146,874.71 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 596,362 | 502,131 | 18,636.31 | 15,691.59 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 704,594 | 610,363 | 22,018.56 | 19,073.84 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 851,994 | 754,015 | 851,994 | 754,015 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 496,199 | 398,220 | 496,199 | 398,220 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 6,370,365 | 6,268,398 | 199,073.91 | 195,887.44 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 4,854,290 | 4,756,197 | 151,696.56 | 148,631.16 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 5,353,369 | 5,254,283 | 167,292.78 | 164,196.34 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 723,348,237 | 723,239,921 | 72,334.82 | 72,323.99 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 714,803,293 | 713,757,669 | 71,480.33 | 71,375.77 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 329,780 | 235,663 | 329,780 | 235,663 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 19,768,179 | 19,666,729 | 1,976.82 | 1,966.67 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 10,527,668 | 10,427,152 | 2,105.11 | 2,085.01 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 19,768,326 | 19,666,876 | 1,976.83 | 1,966.69 |
| map | stable | 10,000 | first | 1 / calls | 1 | 330,280 | 236,163 | 330,280 | 236,163 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 20,588,375 | 20,486,811 | 2,058.84 | 2,048.68 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 19,857,835 | 19,756,271 | 1,985.78 | 1,975.63 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 1,479,256,969 | 1,479,148,078 | 147,925.70 | 147,914.81 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 2,467,787 | 2,369,990 | 77,118.34 | 74,062.19 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 538,456 | 444,339 | 538,456 | 444,339 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 538,477 | 444,280 | 538,477 | 444,280 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 453,627 | 359,430 | 453,627 | 359,430 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 453,604 | 359,487 | 453,604 | 359,487 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 847,517 | 749,538 | 847,517 | 749,538 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 1,131,850 | 1,033,871 | 1,131,850 | 1,033,871 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 188,008 | 94,036 | 188,008 | 94,036 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 704,817 | 610,586 | 22,025.53 | 19,080.81 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 19,978,393 | 19,876,829 | 1,997.84 | 1,987.68 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 531,360 | 437,129 | 16,605 | 13,660.28 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 765,105 | 670,874 | 23,909.53 | 20,964.81 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 20,146,958 | 20,046,033 | 2,014.70 | 2,004.60 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 769,799 | 675,568 | 24,056.22 | 21,111.50 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 12,382,807 | 12,282,047 | 1,238.28 | 1,228.20 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 428,798 | 334,567 | 13,399.94 | 10,455.22 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 596,328 | 502,131 | 18,635.25 | 15,691.59 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 596,609 | 502,412 | 18,644.03 | 15,700.38 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 12,677,681 | 12,576,935 | 1,267.77 | 1,257.69 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 588,901 | 494,670 | 18,403.16 | 15,458.44 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 597,708 | 503,477 | 18,678.38 | 15,733.66 |
| map | stable | 10,000 | last | 1 / calls | 1 | 582,477 | 488,360 | 582,477 | 488,360 |
| map | stable | 10,000 | len | 1 / calls | 1 | 188,006 | 94,034 | 188,006 | 94,034 |
| map | stable | 10,000 | new | 1 / calls | 1 | 424,834 | 324,960 | 424,834 | 324,960 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 694,746 | 596,767 | 694,746 | 596,767 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 1,111,651 | 1,013,672 | 1,111,651 | 1,013,672 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 1,339,363,078 | 1,337,234,823 | 133,936.31 | 133,723.48 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 847,048 | 748,955 | 847,048 | 748,955 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 1,131,381 | 1,033,288 | 1,131,381 | 1,033,288 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 739,156 | 644,959 | 23,098.62 | 20,154.97 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 749,791 | 655,560 | 23,430.97 | 20,486.25 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 596,664 | 502,467 | 18,645.75 | 15,702.09 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 596,001 | 501,804 | 18,625.03 | 15,681.38 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 734,718 | 640,521 | 22,959.94 | 20,016.28 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 744,085 | 649,888 | 23,252.66 | 20,309 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 1,084,628 | 986,649 | 1,084,628 | 986,649 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 496,468 | 398,489 | 496,468 | 398,489 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 851,939 | 753,960 | 851,939 | 753,960 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 496,136 | 398,157 | 496,136 | 398,157 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 1,423,114,875 | 1,422,101,516 | 142,311.49 | 142,210.15 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 4,566,463 | 4,468,370 | 142,701.97 | 139,636.56 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 583,567 | 489,336 | 18,236.47 | 15,291.75 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 764,648 | 670,417 | 23,895.25 | 20,950.53 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 583,081 | 488,850 | 18,221.28 | 15,276.56 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 583,071 | 488,840 | 18,220.97 | 15,276.25 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 763,983 | 669,752 | 23,874.47 | 20,929.75 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 763,617 | 669,386 | 23,863.03 | 20,918.31 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 186,746 | 92,660 | 186,746 | 92,660 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 849,062 | 751,083 | 849,062 | 751,083 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 1,131,858 | 1,033,879 | 1,131,858 | 1,033,879 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 1,084,263 | 986,173 | 1,084,263 | 986,173 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 496,255 | 398,165 | 496,255 | 398,165 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 1,086,983 | 989,004 | 1,086,983 | 989,004 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 496,466 | 398,487 | 496,466 | 398,487 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 5,384,778 | 5,285,692 | 168,274.31 | 165,177.88 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 29,758,741 | 29,657,177 | 2,975.87 | 2,965.72 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 563,004 | 468,773 | 17,593.88 | 14,649.16 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 595,854 | 501,623 | 18,620.44 | 15,675.72 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 704,041 | 609,810 | 22,001.28 | 19,056.56 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 851,986 | 754,007 | 851,986 | 754,007 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 1,189,696 | 1,091,717 | 1,189,696 | 1,091,717 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 19,927,959 | 19,826,395 | 1,992.80 | 1,982.64 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 530,766 | 436,535 | 16,586.44 | 13,641.72 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 704,104 | 609,873 | 22,003.25 | 19,058.53 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 425,725 | 331,608 | 425,725 | 331,608 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 183,275,943 | 183,175,365 | 1,832.76 | 1,831.75 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 425,754 | 331,637 | 425,754 | 331,637 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 184,175,964 | 184,075,386 | 1,841.76 | 1,840.75 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 25,663,089,844 | 25,653,477,911 | 256,630.90 | 256,534.78 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 10,625,785 | 10,527,806 | 332,055.78 | 328,993.94 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 1,227,135 | 1,132,904 | 38,347.97 | 35,403.25 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 545,301 | 451,104 | 545,301 | 451,104 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 620,937 | 526,740 | 620,937 | 526,740 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 17,361,604,197 | 17,361,494,284 | 173,616.04 | 173,614.94 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 16,831,285,480 | 16,820,819,831 | 168,312.85 | 168,208.20 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 865,610 | 771,379 | 27,050.31 | 24,105.59 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 1,220,605 | 1,126,374 | 38,143.91 | 35,199.19 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 1,049,522 | 951,543 | 1,049,522 | 951,543 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 671,109 | 573,130 | 671,109 | 573,130 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 14,531,143 | 14,428,165 | 454,098.22 | 450,880.16 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 5,158,798 | 5,060,705 | 161,212.44 | 158,147.03 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 6,672,142 | 6,573,056 | 208,504.44 | 205,408 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 8,485,110,883 | 8,485,001,619 | 84,851.11 | 84,850.02 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 8,528,197,902 | 8,517,944,926 | 85,281.98 | 85,179.45 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 425,744 | 331,627 | 425,744 | 331,627 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 184,075,800 | 183,975,222 | 1,840.76 | 1,839.75 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 95,799,774 | 95,698,329 | 1,915.96 | 1,913.93 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 184,075,947 | 183,975,369 | 1,840.76 | 1,839.75 |
| map | stable | 100,000 | first | 1 / calls | 1 | 426,244 | 332,127 | 426,244 | 332,127 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 192,275,996 | 192,175,304 | 1,922.76 | 1,921.75 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 184,975,456 | 184,874,764 | 1,849.75 | 1,848.75 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 17,136,565,221 | 17,136,456,153 | 171,365.65 | 171,364.56 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 7,655,837 | 7,557,204 | 239,244.91 | 236,162.62 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 711,134 | 617,017 | 711,134 | 617,017 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 711,153 | 616,956 | 711,153 | 616,956 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 620,842 | 526,645 | 620,842 | 526,645 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 620,821 | 526,704 | 620,821 | 526,704 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 1,043,529 | 945,550 | 1,043,529 | 945,550 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 1,035,173 | 937,194 | 1,035,173 | 937,194 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 188,008 | 94,036 | 188,008 | 94,036 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 1,220,828 | 1,126,597 | 38,150.88 | 35,206.16 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 186,176,014 | 186,075,322 | 1,861.76 | 1,860.75 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 620,927 | 526,696 | 19,403.97 | 16,459.25 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 958,722 | 864,491 | 29,960.06 | 27,015.34 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 191,347,949 | 191,248,070 | 1,913.48 | 1,912.48 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 946,345 | 852,114 | 29,573.28 | 26,628.56 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 114,567,676 | 114,467,339 | 1,145.68 | 1,144.67 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 518,293 | 424,062 | 16,196.66 | 13,251.94 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 865,538 | 771,341 | 27,048.06 | 24,104.41 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 864,580 | 770,383 | 27,018.12 | 24,074.47 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 120,148,859 | 120,047,521 | 1,201.49 | 1,200.48 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 762,882 | 668,651 | 23,840.06 | 20,895.34 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 866,956 | 772,725 | 27,092.38 | 24,147.66 |
| map | stable | 100,000 | last | 1 / calls | 1 | 750,506 | 656,389 | 750,506 | 656,389 |
| map | stable | 100,000 | len | 1 / calls | 1 | 188,006 | 94,034 | 188,006 | 94,034 |
| map | stable | 100,000 | new | 1 / calls | 1 | 424,834 | 324,960 | 424,834 | 324,960 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 893,326 | 795,347 | 893,326 | 795,347 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 1,368,468 | 1,270,489 | 1,368,468 | 1,270,489 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 17,442,404,099 | 17,421,451,528 | 174,424.04 | 174,214.52 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 1,043,060 | 944,967 | 1,043,060 | 944,967 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 1,034,704 | 936,611 | 1,034,704 | 936,611 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 1,273,271 | 1,179,074 | 39,789.72 | 36,846.06 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 1,293,324 | 1,199,093 | 40,416.38 | 37,471.66 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 865,892 | 771,695 | 27,059.12 | 24,115.47 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 864,424 | 770,227 | 27,013.25 | 24,069.59 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 1,269,152 | 1,174,955 | 39,661 | 36,717.34 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 1,286,569 | 1,192,372 | 40,205.28 | 37,261.62 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 1,312,897 | 1,214,918 | 1,312,897 | 1,214,918 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 671,188 | 573,209 | 671,188 | 573,209 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 1,049,467 | 951,488 | 1,049,467 | 951,488 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 671,046 | 573,067 | 671,046 | 573,067 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 17,260,412,967 | 17,250,476,599 | 172,604.13 | 172,504.77 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 5,673,507 | 5,575,414 | 177,297.09 | 174,231.69 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 772,216 | 677,985 | 24,131.75 | 21,187.03 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 958,241 | 864,010 | 29,945.03 | 27,000.31 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 771,730 | 677,499 | 24,116.56 | 21,171.84 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 771,720 | 677,489 | 24,116.25 | 21,171.53 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 957,600 | 863,369 | 29,925 | 26,980.28 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 957,210 | 862,979 | 29,912.81 | 26,968.09 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 186,746 | 92,660 | 186,746 | 92,660 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 1,045,663 | 947,684 | 1,045,663 | 947,684 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 1,035,182 | 937,203 | 1,035,182 | 937,203 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 1,315,326 | 1,217,236 | 1,315,326 | 1,217,236 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 671,964 | 573,874 | 671,964 | 573,874 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 1,315,841 | 1,217,862 | 1,315,841 | 1,217,862 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 671,187 | 573,208 | 671,187 | 573,208 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 6,681,597 | 6,582,511 | 208,799.91 | 205,703.47 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 283,976,362 | 283,875,670 | 2,839.76 | 2,838.76 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 652,571 | 558,340 | 20,392.84 | 17,448.12 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 865,102 | 770,871 | 27,034.44 | 24,089.72 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 1,220,286 | 1,126,055 | 38,133.94 | 35,189.22 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 1,049,514 | 951,535 | 1,049,514 | 951,535 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 1,103,363 | 1,005,384 | 1,103,363 | 1,005,384 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 185,675,580 | 185,574,888 | 1,856.76 | 1,855.75 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 620,333 | 526,102 | 19,385.41 | 16,440.69 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 1,220,115 | 1,125,884 | 38,128.59 | 35,183.88 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 428,561 | 335,050 | 13,392.53 | 10,470.31 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 122,124 | 28,613 | 122,124 | 28,613 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 116,839 | 23,328 | 116,839 | 23,328 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 2,697,976 | 2,599,671 | 84,311.75 | 81,239.72 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 258,854 | 161,372 | 258,854 | 161,372 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 550,027 | 455,680 | 17,188.34 | 14,240 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 122,219 | 28,708 | 122,219 | 28,708 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 121,307 | 27,796 | 121,307 | 27,796 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 287,949 | 194,438 | 2,879.49 | 1,944.38 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 286,543 | 193,032 | 2,865.43 | 1,930.32 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 3,078,393 | 2,980,552 | 96,199.78 | 93,142.25 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 484,503 | 386,782 | 484,503 | 386,782 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 105,994 | 12,483 | 105,994 | 12,483 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 132,820 | 39,309 | 132,820 | 39,309 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 187,870 | 94,359 | 5,870.94 | 2,948.72 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 279,073 | 184,726 | 2,790.73 | 1,847.26 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 288,010 | 194,499 | 2,880.10 | 1,944.99 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 277,711 | 183,364 | 2,777.11 | 1,833.64 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 286,517 | 193,006 | 2,865.17 | 1,930.06 |
| node-store | retained | 100 | len | 1 / call | 1 | 106,003 | 12,492 | 106,003 | 12,492 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 8,296,767 | 8,198,562 | 82,967.67 | 81,985.62 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 4,953,617 | 4,856,135 | 154,800.53 | 151,754.22 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 146,470 | 48,967 | 146,470 | 48,967 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 422,630 | 325,272 | 422,630 | 325,272 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 132,103 | 38,592 | 132,103 | 38,592 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 334,661 | 240,885 | 334,661 | 240,885 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 303,155 | 209,633 | 303,155 | 209,633 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 451,246 | 356,899 | 4,512.46 | 3,568.99 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 516,666 | 422,319 | 5,166.66 | 4,223.19 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 294,578 | 201,056 | 294,578 | 201,056 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 101,377 | 7,866 | 101,377 | 7,866 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 2,549,444 | 2,451,654 | 79,670.12 | 76,614.19 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 298,708 | 204,937 | 298,708 | 204,937 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 289,343 | 195,563 | 289,343 | 195,563 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 7,819,248 | 7,716,430 | 244,351.50 | 241,138.44 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 696,510 | 598,784 | 696,510 | 598,784 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 2,964,699 | 2,865,897 | 92,646.84 | 89,559.28 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 298,803 | 205,032 | 298,803 | 205,032 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 373,674 | 279,894 | 373,674 | 279,894 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 25,795,504 | 25,693,559 | 2,579.55 | 2,569.36 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 25,694,878 | 25,593,047 | 2,569.49 | 2,559.30 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 4,940,299 | 4,842,110 | 154,384.34 | 151,315.94 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 735,536 | 637,314 | 735,536 | 637,314 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 106,734 | 12,954 | 106,734 | 12,954 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 261,647 | 167,628 | 261,647 | 167,628 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 457,145 | 363,365 | 14,285.78 | 11,355.16 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 30,188,379 | 30,086,650 | 3,018.84 | 3,008.66 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 25,795,565 | 25,693,620 | 2,579.56 | 2,569.36 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 30,087,799 | 29,986,171 | 3,008.78 | 2,998.62 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 25,694,852 | 25,593,021 | 2,569.49 | 2,559.30 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 106,743 | 12,963 | 106,743 | 12,963 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 1,329,835,304 | 1,327,818,682 | 132,983.53 | 132,781.87 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 18,425,205 | 18,319,797 | 575,787.66 | 572,493.66 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 348,335 | 250,609 | 348,335 | 250,609 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,177,520 | 1,079,794 | 1,177,520 | 1,079,794 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 260,465 | 166,446 | 260,465 | 166,446 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 601,520 | 507,873 | 601,520 | 507,873 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 591,667 | 497,896 | 591,667 | 497,896 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 79,305,363 | 79,203,811 | 7,930.54 | 7,920.38 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 93,652,385 | 93,550,855 | 9,365.24 | 9,355.09 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 503,245 | 409,474 | 503,245 | 409,474 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 102,117 | 8,337 | 102,117 | 8,337 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 6,089,194 | 5,990,294 | 190,287.31 | 187,196.69 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 549,624 | 455,513 | 549,624 | 455,513 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 375,954 | 281,843 | 375,954 | 281,843 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 16,808,829 | 16,703,087 | 525,275.91 | 521,971.47 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 796,379 | 698,313 | 796,379 | 698,313 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 8,449,585 | 8,348,052 | 264,049.53 | 260,876.62 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 549,719 | 455,608 | 549,719 | 455,608 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 460,841 | 366,730 | 460,841 | 366,730 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 264,948,340 | 264,846,433 | 2,649.48 | 2,648.46 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 263,947,650 | 263,845,730 | 2,639.48 | 2,638.46 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 5,747,980 | 5,649,814 | 179,624.38 | 176,556.69 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 1,236,486 | 1,138,095 | 1,236,486 | 1,138,095 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 106,738 | 12,967 | 106,738 | 12,967 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 598,607 | 504,496 | 598,607 | 504,496 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 551,883 | 457,772 | 17,246.34 | 14,305.38 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 307,285,878 | 307,183,935 | 3,072.86 | 3,071.84 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 264,948,401 | 264,846,494 | 2,649.48 | 2,648.46 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 306,285,539 | 306,183,596 | 3,062.86 | 3,061.84 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 263,947,624 | 263,845,704 | 2,639.48 | 2,638.46 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 106,747 | 12,976 | 106,747 | 12,976 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 14,817,714,498 | 14,797,863,611 | 148,177.14 | 147,978.64 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 35,208,835 | 35,102,883 | 1,100,276.09 | 1,096,965.09 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 613,854 | 515,778 | 613,854 | 515,778 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,871,643 | 1,773,577 | 1,871,643 | 1,773,577 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 597,654 | 503,543 | 597,654 | 503,543 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 891,982 | 797,982 | 891,982 | 797,982 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 689,827 | 595,846 | 689,827 | 595,846 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 787,351,227 | 787,249,531 | 7,873.51 | 7,872.50 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 988,741,268 | 988,639,898 | 9,887.41 | 9,886.40 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 517,038 | 423,391 | 517,038 | 423,391 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 102,121 | 8,350 | 102,121 | 8,350 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 580,693 | 486,483 | 18,146.66 | 15,202.59 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 208,424 | 114,237 | 208,424 | 114,237 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 203,408 | 109,191 | 203,408 | 109,191 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,961,716 | 2,862,816 | 92,553.62 | 89,463 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 427,072 | 328,891 | 427,072 | 328,891 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 726,099 | 631,053 | 22,690.59 | 19,720.41 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 208,480 | 114,308 | 208,480 | 114,308 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 207,885 | 113,668 | 207,885 | 113,668 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 377,671 | 283,568 | 3,776.71 | 2,835.68 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 376,628 | 282,402 | 3,766.28 | 2,824.02 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 3,162,444 | 3,064,133 | 98,826.38 | 95,754.16 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 476,569 | 378,118 | 476,569 | 378,118 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 188,326 | 94,347 | 188,326 | 94,347 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 219,437 | 125,334 | 219,437 | 125,334 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 274,742 | 180,639 | 8,585.69 | 5,644.97 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 368,199 | 273,260 | 3,681.99 | 2,732.60 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 377,732 | 283,629 | 3,777.32 | 2,836.29 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 367,202 | 272,140 | 3,672.02 | 2,721.40 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 376,602 | 282,376 | 3,766.02 | 2,823.76 |
| node-store | stable | 100 | len | 1 / call | 1 | 188,335 | 94,356 | 188,335 | 94,356 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 8,479,518 | 8,380,747 | 84,795.18 | 83,807.47 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 5,196,237 | 5,098,056 | 162,382.41 | 159,314.25 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 232,431 | 134,412 | 232,431 | 134,412 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 588,248 | 490,067 | 588,248 | 490,067 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 218,755 | 124,538 | 218,755 | 124,538 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 426,815 | 332,492 | 426,815 | 332,492 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 416,688 | 322,455 | 416,688 | 322,455 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 556,251 | 461,189 | 5,562.51 | 4,611.89 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 627,230 | 532,168 | 6,272.30 | 5,321.68 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 386,143 | 292,024 | 386,143 | 292,024 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 183,611 | 89,632 | 183,611 | 89,632 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 2,757,295 | 2,659,463 | 86,165.47 | 83,108.22 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 386,338 | 292,106 | 386,338 | 292,106 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 377,166 | 282,830 | 377,166 | 282,830 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 8,285,834 | 8,182,700 | 258,932.31 | 255,709.38 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 789,371 | 691,170 | 789,371 | 691,170 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 3,191,432 | 3,092,344 | 99,732.25 | 96,635.75 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 386,433 | 292,201 | 386,433 | 292,201 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 461,550 | 367,252 | 461,550 | 367,252 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 26,305,184 | 26,202,892 | 2,630.52 | 2,620.29 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 26,205,088 | 26,102,837 | 2,620.51 | 2,610.28 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 5,202,053 | 5,103,642 | 162,564.16 | 159,488.81 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 898,511 | 799,975 | 898,511 | 799,975 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 188,997 | 94,699 | 188,997 | 94,699 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 348,675 | 254,339 | 348,675 | 254,339 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 545,605 | 451,269 | 17,050.16 | 14,102.16 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 30,571,142 | 30,469,419 | 3,057.11 | 3,046.94 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 26,305,245 | 26,202,953 | 2,630.52 | 2,620.30 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 30,471,080 | 30,369,398 | 3,047.11 | 3,036.94 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 26,205,062 | 26,102,811 | 2,620.51 | 2,610.28 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 189,006 | 94,708 | 189,006 | 94,708 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 1,352,263,059 | 1,350,233,724 | 135,226.31 | 135,023.37 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 18,743,494 | 18,637,823 | 585,734.19 | 582,431.97 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 436,771 | 338,460 | 436,771 | 338,460 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,351,697 | 1,253,534 | 1,351,697 | 1,253,534 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 347,686 | 253,360 | 347,686 | 253,360 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 702,143 | 608,035 | 702,143 | 608,035 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 684,829 | 590,645 | 684,829 | 590,645 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 79,543,849 | 79,441,681 | 7,954.38 | 7,944.17 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 96,901,606 | 96,800,046 | 9,690.16 | 9,680.00 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 602,226 | 508,042 | 602,226 | 508,042 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 184,301 | 89,975 | 184,301 | 89,975 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 6,212,494 | 6,113,382 | 194,140.44 | 191,043.19 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 636,909 | 542,452 | 636,909 | 542,452 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 462,895 | 368,600 | 462,895 | 368,600 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 17,158,269 | 17,052,147 | 536,195.91 | 532,879.59 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 888,696 | 790,290 | 888,696 | 790,290 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 8,592,675 | 8,490,910 | 268,521.09 | 265,340.94 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 637,005 | 542,561 | 637,005 | 542,561 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 547,576 | 453,367 | 547,576 | 453,367 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 269,161,907 | 269,059,857 | 2,691.62 | 2,690.60 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 268,161,518 | 268,059,468 | 2,681.62 | 2,680.59 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 6,064,138 | 5,965,601 | 189,504.31 | 186,425.03 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 1,398,358 | 1,299,794 | 1,398,358 | 1,299,794 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 188,811 | 94,589 | 188,811 | 94,589 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 605,953 | 511,658 | 605,953 | 511,658 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 640,208 | 545,913 | 20,006.50 | 17,059.78 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 310,146,925 | 310,045,616 | 3,101.47 | 3,100.46 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 269,161,968 | 269,059,918 | 2,691.62 | 2,690.60 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 309,146,582 | 309,045,273 | 3,091.47 | 3,090.45 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 268,161,492 | 268,059,442 | 2,681.61 | 2,680.59 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 188,820 | 94,598 | 188,820 | 94,598 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 15,145,689,622 | 15,125,780,213 | 151,456.90 | 151,257.80 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 35,667,051 | 35,560,654 | 1,114,595.34 | 1,111,270.44 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 701,185 | 602,763 | 701,185 | 602,763 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,962,316 | 1,864,005 | 1,962,316 | 1,864,005 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 604,812 | 510,603 | 604,812 | 510,603 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 984,836 | 890,633 | 984,836 | 890,633 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 785,115 | 690,906 | 785,115 | 690,906 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 806,359,138 | 806,256,869 | 8,063.59 | 8,062.57 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 1,023,100,340 | 1,022,999,343 | 10,231.00 | 10,229.99 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 611,031 | 516,828 | 611,031 | 516,828 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 184,096 | 89,874 | 184,096 | 89,874 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,906,710 | 1,808,248 | 59,584.69 | 56,507.75 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 336,768 | 239,226 | 336,768 | 239,226 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 221,877 | 124,335 | 221,877 | 124,335 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 105,946 | 12,435 | 105,946 | 12,435 |
| rtree | retained | 100 | len | 1 / call | 1 | 105,952 | 12,441 | 105,952 | 12,441 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,809,081 | 3,710,959 | 38,090.81 | 37,109.59 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,569,909 | 1,471,458 | 49,059.66 | 45,983.06 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 220,445 | 122,903 | 220,445 | 122,903 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 220,445 | 122,903 | 220,445 | 122,903 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 113,387 | 15,845 | 113,387 | 15,845 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 113,141 | 15,599 | 113,141 | 15,599 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 220,680 | 123,138 | 220,680 | 123,138 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 126,254 | 32,743 | 126,254 | 32,743 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 112,892 | 19,381 | 112,892 | 19,381 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 398,534 | 304,187 | 3,985.34 | 3,041.87 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 349,844 | 255,497 | 3,498.44 | 2,554.97 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 338,160 | 243,813 | 3,381.60 | 2,438.13 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 907,260 | 812,913 | 9,072.60 | 8,129.13 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 325,054 | 230,583 | 3,250.54 | 2,305.83 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 130,883 | 37,372 | 130,883 | 37,372 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 111,604 | 18,093 | 111,604 | 18,093 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 182,769 | 89,128 | 182,769 | 89,128 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,913,592 | 3,814,763 | 122,299.75 | 119,211.34 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,065,014 | 967,472 | 1,065,014 | 967,472 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,060,014 | 962,472 | 1,060,014 | 962,472 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 106,066 | 12,555 | 106,066 | 12,555 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 106,072 | 12,561 | 106,072 | 12,561 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 950,958,485 | 948,873,480 | 95,095.85 | 94,887.35 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 8,051,032 | 7,946,610 | 251,594.75 | 248,331.56 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 978,141 | 880,599 | 978,141 | 880,599 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 978,141 | 880,599 | 978,141 | 880,599 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 193,396 | 95,854 | 193,396 | 95,854 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 193,150 | 95,608 | 193,150 | 95,608 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 978,021 | 880,479 | 978,021 | 880,479 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 871,158 | 776,815 | 871,158 | 776,815 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 193,352 | 99,845 | 193,352 | 99,845 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 55,285,841 | 55,185,103 | 5,528.58 | 5,518.51 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 48,617,895 | 48,517,529 | 4,861.79 | 4,851.75 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 48,844,827 | 48,743,575 | 4,884.48 | 4,874.36 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 101,614,574 | 101,513,836 | 10,161.46 | 10,151.38 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 46,472,277 | 46,370,477 | 4,647.23 | 4,637.05 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 965,592 | 871,249 | 965,592 | 871,249 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 191,839 | 98,332 | 191,839 | 98,332 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 990,310 | 895,702 | 990,310 | 895,702 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 4,808,709 | 4,710,123 | 150,272.16 | 147,191.34 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 2,107,319 | 2,009,424 | 2,107,319 | 2,009,424 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,564,732 | 1,466,837 | 1,564,732 | 1,466,837 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 106,066 | 12,555 | 106,066 | 12,555 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 106,072 | 12,561 | 106,072 | 12,561 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 15,259,821,149 | 15,239,319,788 | 152,598.21 | 152,393.20 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 27,613,750 | 27,509,362 | 862,929.69 | 859,667.56 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 3,504,950 | 3,406,057 | 3,504,950 | 3,406,057 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 3,504,950 | 3,406,057 | 3,504,950 | 3,406,057 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 274,640 | 176,745 | 274,640 | 176,745 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 274,615 | 176,834 | 274,615 | 176,834 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 3,504,010 | 3,405,148 | 3,504,010 | 3,405,148 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 1,440,182 | 1,345,486 | 1,440,182 | 1,345,486 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 274,541 | 180,795 | 274,541 | 180,795 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 546,426,654 | 546,326,232 | 5,464.27 | 5,463.26 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 479,059,454 | 478,958,608 | 4,790.59 | 4,789.59 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 480,017,729 | 479,917,282 | 4,800.18 | 4,799.17 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 982,527,464 | 982,427,042 | 9,825.27 | 9,824.27 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 458,063,765 | 457,962,724 | 4,580.64 | 4,579.63 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 3,009,197 | 2,914,271 | 3,009,197 | 2,914,271 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 273,052 | 179,306 | 273,052 | 179,306 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 1,740,410 | 1,645,842 | 1,740,410 | 1,645,842 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,930,505 | 1,831,393 | 60,328.28 | 57,231.03 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 500,133 | 401,902 | 500,133 | 401,902 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 386,556 | 288,325 | 386,556 | 288,325 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 188,102 | 94,016 | 188,102 | 94,016 |
| rtree | stable | 100 | len | 1 / call | 1 | 188,108 | 94,022 | 188,108 | 94,022 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,020,215 | 3,921,302 | 40,202.15 | 39,213.02 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,779,384 | 1,680,272 | 55,605.75 | 52,508.50 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 385,793 | 287,692 | 385,793 | 287,692 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 385,793 | 287,692 | 385,793 | 287,692 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 197,520 | 99,289 | 197,520 | 99,289 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 197,502 | 99,401 | 197,502 | 99,401 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 385,842 | 287,611 | 385,842 | 287,611 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 211,444 | 117,327 | 211,444 | 117,327 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 197,531 | 103,414 | 197,531 | 103,414 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 496,895 | 401,942 | 4,968.95 | 4,019.42 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 449,638 | 354,685 | 4,496.38 | 3,546.85 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 436,208 | 341,255 | 4,362.08 | 3,412.55 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,048,836 | 953,883 | 10,488.36 | 9,538.83 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 423,465 | 328,388 | 4,234.65 | 3,283.88 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 216,589 | 122,472 | 216,589 | 122,472 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 196,013 | 101,896 | 196,013 | 101,896 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 272,675 | 178,703 | 272,675 | 178,703 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 4,078,601 | 3,979,655 | 127,456.28 | 124,364.22 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,311,234 | 1,213,003 | 1,311,234 | 1,213,003 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,145,842 | 1,047,611 | 1,145,842 | 1,047,611 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 188,222 | 94,136 | 188,222 | 94,136 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 188,228 | 94,142 | 188,228 | 94,142 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 965,453,708 | 963,353,989 | 96,545.37 | 96,335.40 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 8,349,978 | 8,245,049 | 260,936.81 | 257,657.78 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 1,064,716 | 966,594 | 1,064,716 | 966,594 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 1,064,716 | 966,594 | 1,064,716 | 966,594 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 277,754 | 179,523 | 277,754 | 179,523 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 277,533 | 179,411 | 277,533 | 179,411 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 1,064,941 | 966,710 | 1,064,941 | 966,710 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 884,306 | 789,622 | 884,306 | 789,622 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 277,457 | 183,361 | 277,457 | 183,361 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 56,938,692 | 56,837,852 | 5,693.87 | 5,683.79 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 50,402,000 | 50,301,561 | 5,040.20 | 5,030.16 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 50,497,674 | 50,396,320 | 5,049.77 | 5,039.63 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 107,417,726 | 107,316,886 | 10,741.77 | 10,731.69 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 48,140,702 | 48,038,819 | 4,814.07 | 4,803.88 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 1,060,153 | 965,469 | 1,060,153 | 965,469 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 275,935 | 181,839 | 275,935 | 181,839 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 1,005,998 | 910,812 | 1,005,998 | 910,812 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 4,792,112 | 4,693,166 | 149,753.50 | 146,661.44 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,948,521 | 1,850,290 | 1,948,521 | 1,850,290 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,489,316 | 1,391,085 | 1,489,316 | 1,391,085 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 188,222 | 94,136 | 188,222 | 94,136 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 188,228 | 94,142 | 188,228 | 94,142 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 15,408,013,170 | 15,387,425,647 | 154,080.13 | 153,874.26 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 27,560,693 | 27,455,492 | 861,271.66 | 857,984.12 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 3,680,254 | 3,580,912 | 3,680,254 | 3,580,912 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 3,680,254 | 3,580,912 | 3,680,254 | 3,580,912 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 278,194 | 179,963 | 278,194 | 179,963 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 278,194 | 180,072 | 278,194 | 180,072 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 3,679,974 | 3,580,657 | 3,679,974 | 3,580,657 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 1,131,389 | 1,036,601 | 1,131,389 | 1,036,601 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 278,063 | 183,967 | 278,063 | 183,967 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 561,257,278 | 561,156,773 | 5,612.57 | 5,611.57 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 495,183,310 | 495,082,362 | 4,951.83 | 4,950.82 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 494,848,351 | 494,747,823 | 4,948.48 | 4,947.48 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 1,038,881,241 | 1,038,780,736 | 10,388.81 | 10,387.81 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 473,057,883 | 472,956,740 | 4,730.58 | 4,729.57 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 3,114,410 | 3,019,382 | 3,114,410 | 3,019,382 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 276,565 | 182,469 | 276,565 | 182,469 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 1,595,338 | 1,500,420 | 1,595,338 | 1,500,420 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 129,032 | 35,521 | 129,032 | 35,521 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 200,358 | 106,847 | 2,003.58 | 1,068.47 |
| set | retained | 100 | any-first | 1 / keys | 1 | 129,014 | 35,503 | 129,014 | 35,503 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 200,338 | 106,827 | 2,003.38 | 1,068.27 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 8,155,871 | 8,058,451 | 81,558.71 | 80,584.51 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 3,333,730 | 3,236,310 | 104,179.06 | 101,134.69 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 104,969 | 7,549 | 104,969 | 7,549 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 348,085 | 254,574 | 10,877.66 | 7,955.44 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 445,991 | 352,480 | 13,937.22 | 11,015 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 6,356,007 | 6,255,722 | 63,560.07 | 62,557.22 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 6,187,284 | 6,088,904 | 61,872.84 | 60,889.04 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 3,275,035 | 3,174,657 | 32,750.35 | 31,746.57 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,809,258 | 3,711,023 | 38,092.58 | 37,110.23 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,604,844 | 1,507,569 | 50,151.38 | 47,111.53 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,942,316 | 1,845,041 | 60,697.38 | 57,657.53 |
| set | retained | 100 | find-first | 1 / keys | 1 | 128,980 | 35,469 | 128,980 | 35,469 |
| set | retained | 100 | find-last | 100 / keys | 1 | 200,020 | 106,509 | 2,000.20 | 1,065.09 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 200,107 | 106,596 | 2,001.07 | 1,065.96 |
| set | retained | 100 | first | 1 / call | 1 | 129,381 | 35,870 | 129,381 | 35,870 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 199,342 | 105,831 | 1,993.42 | 1,058.31 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 200,033 | 106,522 | 2,000.33 | 1,065.22 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 5,753,762 | 5,654,443 | 57,537.62 | 56,544.43 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 346,714 | 253,203 | 10,834.81 | 7,912.59 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 444,364 | 350,853 | 13,886.38 | 10,964.16 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,602,601 | 1,505,212 | 50,081.28 | 47,037.88 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,931,051 | 1,833,662 | 60,345.34 | 57,301.94 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 234,912 | 137,492 | 234,912 | 137,492 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 3,364,011 | 3,263,612 | 33,640.11 | 32,636.12 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,900,568 | 3,802,333 | 39,005.68 | 38,023.33 |
| set | retained | 100 | is-empty | 1 / call | 1 | 105,942 | 12,431 | 105,942 | 12,431 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 144,021 | 50,510 | 5,760.84 | 2,020.40 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 201,220 | 107,709 | 2,012.20 | 1,077.09 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 147,118 | 53,607 | 4,597.44 | 1,675.22 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 149,813 | 56,302 | 4,681.66 | 1,759.44 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 202,549 | 109,038 | 2,025.49 | 1,090.38 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 145,815 | 52,304 | 4,556.72 | 1,634.50 |
| set | retained | 100 | last | 1 / call | 1 | 129,582 | 36,071 | 129,582 | 36,071 |
| set | retained | 100 | len | 1 / call | 1 | 105,951 | 12,440 | 105,951 | 12,440 |
| set | retained | 100 | new-empty | 1 / call | 1 | 282,200 | 182,895 | 282,200 | 182,895 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 3,314,693 | 3,217,273 | 103,584.16 | 100,539.78 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 3,336,257 | 3,238,837 | 104,258.03 | 101,213.66 |
| set | retained | 100 | populate | 100 / entry | 1 | 5,130,950 | 5,033,726 | 51,309.50 | 50,337.26 |
| set | retained | 100 | range-empty | 1 / call | 1 | 129,297 | 35,786 | 129,297 | 35,786 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 163,608 | 70,097 | 5,112.75 | 2,190.53 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 164,425 | 70,914 | 5,138.28 | 2,216.06 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 163,447 | 69,936 | 5,107.72 | 2,185.50 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 164,659 | 71,148 | 5,145.59 | 2,223.38 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 101,195 | 7,684 | 101,195 | 7,684 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 845,649 | 748,260 | 26,426.53 | 23,383.12 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 3,354,203 | 3,256,814 | 104,818.84 | 101,775.44 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 5,251,691 | 5,154,271 | 52,516.91 | 51,542.71 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 845,083 | 747,694 | 26,408.84 | 23,365.44 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 3,357,605 | 3,260,216 | 104,925.16 | 101,881.75 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,604,680 | 1,507,405 | 50,146.25 | 47,106.41 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,946,517 | 1,849,242 | 60,828.66 | 57,788.81 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 277,295 | 183,784 | 2,772.95 | 1,837.84 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 146,315 | 52,804 | 4,572.34 | 1,650.12 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 144,423 | 50,912 | 4,513.22 | 1,591 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 10,039,551 | 9,938,618 | 100,395.51 | 99,386.18 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 12,376,757 | 12,180,173 | 61,883.79 | 60,900.86 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 235,267 | 141,756 | 235,267 | 141,756 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 11,487,181 | 11,386,885 | 1,148.72 | 1,138.69 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 235,249 | 141,738 | 235,249 | 141,738 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 11,487,161 | 11,386,865 | 1,148.72 | 1,138.69 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 1,615,085,829 | 1,614,111,640 | 161,508.58 | 161,411.16 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 6,333,012 | 6,235,592 | 197,906.62 | 194,862.25 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 105,089 | 7,669 | 105,089 | 7,669 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 580,508 | 487,115 | 18,140.88 | 15,222.34 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,047,796 | 954,403 | 32,743.62 | 29,825.09 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 1,142,936,055 | 1,142,827,788 | 114,293.61 | 114,282.78 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 1,059,215,328 | 1,058,161,671 | 105,921.53 | 105,816.17 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 545,473,379 | 545,364,868 | 54,547.34 | 54,536.49 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 709,625,395 | 708,574,331 | 70,962.54 | 70,857.43 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,646,657 | 2,549,237 | 82,708.03 | 79,663.66 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 3,271,366 | 3,173,946 | 102,230.19 | 99,185.81 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 235,215 | 141,704 | 235,215 | 141,704 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 11,467,043 | 11,366,747 | 1,146.70 | 1,136.67 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 11,467,130 | 11,366,834 | 1,146.71 | 1,136.68 |
| set | retained | 10,000 | first | 1 / call | 1 | 235,616 | 142,105 | 235,616 | 142,105 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 11,456,345 | 11,356,049 | 1,145.63 | 1,135.60 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 11,516,436 | 11,416,140 | 1,151.64 | 1,141.61 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 1,115,140,348 | 1,115,031,810 | 111,514.03 | 111,503.18 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 579,265 | 485,872 | 18,102.03 | 15,183.50 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 1,046,297 | 952,904 | 32,696.78 | 29,778.25 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,641,902 | 2,544,627 | 82,559.44 | 79,519.59 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 3,247,267 | 3,149,992 | 101,477.09 | 98,437.25 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 517,738 | 420,318 | 517,738 | 420,318 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 553,119,305 | 553,011,058 | 55,311.93 | 55,301.11 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 706,823,098 | 705,789,685 | 70,682.31 | 70,578.97 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 106,062 | 12,551 | 106,062 | 12,551 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 512,045 | 418,534 | 16,001.41 | 13,079.19 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 11,577,023 | 11,476,727 | 1,157.70 | 1,147.67 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 334,239 | 240,728 | 10,444.97 | 7,522.75 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 594,437 | 500,926 | 18,576.16 | 15,653.94 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 11,911,756 | 11,811,834 | 1,191.18 | 1,181.18 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 424,102 | 330,591 | 13,253.19 | 10,330.97 |
| set | retained | 10,000 | last | 1 / call | 1 | 324,453 | 230,942 | 324,453 | 230,942 |
| set | retained | 10,000 | len | 1 / call | 1 | 106,071 | 12,560 | 106,071 | 12,560 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 442,200 | 342,895 | 442,200 | 342,895 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 6,396,566 | 6,299,146 | 199,892.69 | 196,848.31 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 6,398,230 | 6,300,810 | 199,944.69 | 196,900.31 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 928,799,976 | 926,723,758 | 92,880.00 | 92,672.38 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 324,796 | 231,285 | 324,796 | 231,285 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 592,219 | 498,708 | 18,506.84 | 15,584.62 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 590,464 | 496,985 | 18,452 | 15,530.78 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 590,274 | 496,795 | 18,446.06 | 15,524.84 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 589,754 | 496,275 | 18,429.81 | 15,508.59 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 101,195 | 7,684 | 101,195 | 7,684 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 2,119,028 | 2,021,753 | 66,219.62 | 63,179.78 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 6,278,195 | 6,180,920 | 196,193.59 | 193,153.75 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 1,060,154,407 | 1,059,158,609 | 106,015.44 | 105,915.86 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 2,118,494 | 2,021,219 | 66,202.94 | 63,163.09 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 6,281,629 | 6,184,354 | 196,300.91 | 193,261.06 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,657,524 | 2,560,104 | 83,047.62 | 80,003.25 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 3,333,053 | 3,235,633 | 104,157.91 | 101,113.53 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 19,206,798 | 19,106,502 | 1,920.68 | 1,910.65 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 333,436 | 239,925 | 10,419.88 | 7,497.66 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 422,931 | 329,420 | 13,216.59 | 10,294.38 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 1,795,634,454 | 1,795,525,928 | 179,563.45 | 179,552.59 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 2,125,926,314 | 2,123,809,002 | 106,296.32 | 106,190.45 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 331,283 | 237,772 | 331,283 | 237,772 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 107,006,451 | 106,906,188 | 1,070.06 | 1,069.06 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 331,265 | 237,754 | 331,265 | 237,754 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 107,006,431 | 106,906,168 | 1,070.06 | 1,069.06 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 20,737,319,909 | 20,727,744,285 | 207,373.20 | 207,277.44 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 7,101,180 | 7,003,299 | 221,911.88 | 218,853.09 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 105,089 | 7,669 | 105,089 | 7,669 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 851,513 | 757,767 | 26,609.78 | 23,680.22 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,612,136 | 1,518,390 | 50,379.25 | 47,449.69 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 13,479,780,148 | 13,479,671,174 | 134,797.80 | 134,796.71 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 12,374,916,427 | 12,364,564,869 | 123,749.16 | 123,645.65 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 6,562,341,295 | 6,562,232,377 | 65,623.41 | 65,622.32 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 8,317,852,199 | 8,307,530,465 | 83,178.52 | 83,075.30 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 3,404,466 | 3,306,598 | 106,389.56 | 103,331.19 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 4,235,082 | 4,137,214 | 132,346.31 | 129,287.94 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 331,231 | 237,720 | 331,231 | 237,720 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 106,806,313 | 106,706,050 | 1,068.06 | 1,067.06 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 106,806,400 | 106,706,137 | 1,068.06 | 1,067.06 |
| set | retained | 100,000 | first | 1 / call | 1 | 331,632 | 238,121 | 331,632 | 238,121 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 106,705,615 | 106,605,352 | 1,067.06 | 1,066.05 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 107,305,706 | 107,205,443 | 1,073.06 | 1,072.05 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 13,284,911,601 | 13,284,802,973 | 132,849.12 | 132,848.03 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 850,398 | 756,652 | 26,574.94 | 23,645.38 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 1,610,765 | 1,517,019 | 50,336.41 | 47,406.84 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 3,377,676 | 3,280,023 | 105,552.38 | 102,500.72 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 4,232,540 | 4,134,817 | 132,266.88 | 129,213.03 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 934,492 | 836,611 | 934,492 | 836,611 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 6,609,669,888 | 6,609,561,614 | 66,096.70 | 66,095.62 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 8,250,495,512 | 8,240,398,795 | 82,504.96 | 82,403.99 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 106,062 | 12,551 | 106,062 | 12,551 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 924,840 | 830,976 | 28,901.25 | 25,968 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 107,906,293 | 107,806,030 | 1,079.06 | 1,078.06 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 512,552 | 418,688 | 16,017.25 | 13,084 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 755,632 | 661,768 | 23,613.50 | 20,680.25 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 114,919,051 | 114,818,461 | 1,149.19 | 1,148.18 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 925,717 | 831,853 | 28,928.66 | 25,995.41 |
| set | retained | 100,000 | last | 1 / call | 1 | 742,808 | 648,944 | 742,808 | 648,944 |
| set | retained | 100,000 | len | 1 / call | 1 | 106,071 | 12,560 | 106,071 | 12,560 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 442,200 | 342,895 | 442,200 | 342,895 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 7,059,219 | 6,961,597 | 220,600.59 | 217,549.91 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 8,630,748 | 8,532,895 | 269,710.88 | 266,652.97 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 12,471,028,905 | 12,450,431,324 | 124,710.29 | 124,504.31 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 743,321 | 649,457 | 743,321 | 649,457 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 932,247 | 838,383 | 29,132.72 | 26,199.47 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 931,749 | 837,750 | 29,117.16 | 26,179.69 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 929,696 | 835,862 | 29,053 | 26,120.69 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 931,343 | 837,344 | 29,104.47 | 26,167 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 101,195 | 7,684 | 101,195 | 7,684 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 2,899,437 | 2,801,714 | 90,607.41 | 87,553.56 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 7,021,841 | 6,924,085 | 219,432.53 | 216,377.66 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 13,222,663,565 | 13,212,892,309 | 132,226.64 | 132,128.92 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 2,898,935 | 2,801,212 | 90,591.72 | 87,537.88 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 7,025,307 | 6,927,551 | 219,540.84 | 216,485.97 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 3,398,985 | 3,301,130 | 106,218.28 | 103,160.31 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 4,270,583 | 4,172,728 | 133,455.72 | 130,397.75 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 184,206,068 | 184,105,805 | 1,842.06 | 1,841.06 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 511,749 | 417,885 | 15,992.16 | 13,058.91 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 924,546 | 830,682 | 28,892.06 | 25,958.81 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 20,852,051,645 | 20,851,942,136 | 208,520.52 | 208,519.42 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 24,342,343,183 | 24,321,571,490 | 121,711.72 | 121,607.86 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 215,110 | 120,879 | 215,110 | 120,879 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 289,532 | 195,301 | 2,895.32 | 1,953.01 |
| set | stable | 100 | any-first | 1 / keys | 1 | 215,092 | 120,861 | 215,092 | 120,861 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 289,512 | 195,281 | 2,895.12 | 1,952.81 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 8,511,642 | 8,413,560 | 85,116.42 | 84,135.60 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 3,585,250 | 3,487,168 | 112,039.06 | 108,974 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 187,125 | 89,130 | 187,125 | 89,130 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 501,254 | 407,012 | 15,664.19 | 12,719.12 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 599,270 | 505,028 | 18,727.19 | 15,782.12 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 6,431,572 | 6,330,587 | 64,315.72 | 63,305.87 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 6,289,163 | 6,190,088 | 62,891.63 | 61,900.88 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 3,300,572 | 3,199,750 | 33,005.72 | 31,997.50 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,097,621 | 3,998,567 | 40,976.21 | 39,985.67 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,828,540 | 1,730,556 | 57,141.88 | 54,079.88 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,136,574 | 2,038,590 | 66,767.94 | 63,705.94 |
| set | stable | 100 | find-first | 1 / keys | 1 | 215,058 | 120,827 | 215,058 | 120,827 |
| set | stable | 100 | find-last | 100 / keys | 1 | 289,194 | 194,963 | 2,891.94 | 1,949.63 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 289,281 | 195,050 | 2,892.81 | 1,950.50 |
| set | stable | 100 | first | 1 / call | 1 | 215,459 | 121,228 | 215,459 | 121,228 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 288,516 | 194,285 | 2,885.16 | 1,942.85 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 289,207 | 194,976 | 2,892.07 | 1,949.76 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,862,598 | 5,762,587 | 58,625.98 | 57,625.87 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 499,883 | 405,641 | 15,621.34 | 12,676.28 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 597,643 | 503,401 | 18,676.34 | 15,731.28 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,839,243 | 1,741,279 | 57,476.34 | 54,414.97 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,146,264 | 2,048,300 | 67,070.75 | 64,009.38 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 399,910 | 301,828 | 399,910 | 301,828 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 3,428,658 | 3,327,826 | 34,286.58 | 33,278.26 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 4,175,109 | 4,076,055 | 41,751.09 | 40,760.55 |
| set | stable | 100 | is-empty | 1 / call | 1 | 188,098 | 94,012 | 188,098 | 94,012 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 230,780 | 136,549 | 9,231.20 | 5,461.96 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 290,394 | 196,163 | 2,903.94 | 1,961.63 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 233,877 | 139,646 | 7,308.66 | 4,363.94 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 237,706 | 143,475 | 7,428.31 | 4,483.59 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 290,917 | 196,686 | 2,909.17 | 1,966.86 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 232,568 | 138,337 | 7,267.75 | 4,323.03 |
| set | stable | 100 | last | 1 / call | 1 | 215,654 | 121,423 | 215,654 | 121,423 |
| set | stable | 100 | len | 1 / call | 1 | 188,107 | 94,021 | 188,107 | 94,021 |
| set | stable | 100 | new-empty | 1 / call | 1 | 436,012 | 336,132 | 436,012 | 336,132 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 3,632,207 | 3,534,114 | 113,506.47 | 110,441.06 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 3,628,868 | 3,530,775 | 113,402.12 | 110,336.72 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,424,289 | 5,326,366 | 54,242.89 | 53,263.66 |
| set | stable | 100 | range-empty | 1 / call | 1 | 215,375 | 121,144 | 215,375 | 121,144 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 251,048 | 156,817 | 7,845.25 | 4,900.53 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 251,865 | 157,625 | 7,870.78 | 4,925.78 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 250,852 | 156,612 | 7,839.12 | 4,894.12 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 252,079 | 157,839 | 7,877.47 | 4,932.47 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 183,351 | 89,265 | 183,351 | 89,265 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 982,224 | 884,260 | 30,694.50 | 27,633.12 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 3,620,182 | 3,522,218 | 113,130.69 | 110,069.31 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 5,597,705 | 5,499,623 | 55,977.05 | 54,996.23 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 981,658 | 883,694 | 30,676.81 | 27,615.44 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 3,623,584 | 3,525,620 | 113,237 | 110,175.62 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,828,504 | 1,730,520 | 57,140.75 | 54,078.75 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,144,175 | 2,046,191 | 67,005.47 | 63,943.47 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 366,469 | 272,238 | 3,664.69 | 2,722.38 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 233,074 | 138,843 | 7,283.56 | 4,338.84 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 231,157 | 136,926 | 7,223.66 | 4,278.94 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 10,255,269 | 10,153,903 | 102,552.69 | 101,539.03 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 12,624,278 | 12,426,263 | 63,121.39 | 62,131.32 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 322,397 | 228,166 | 322,397 | 228,166 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 11,871,094 | 11,770,078 | 1,187.11 | 1,177.01 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 322,379 | 228,148 | 322,379 | 228,148 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 11,871,074 | 11,770,058 | 1,187.11 | 1,177.01 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 1,665,334,183 | 1,664,354,266 | 166,533.42 | 166,435.43 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 6,825,079 | 6,726,997 | 213,283.72 | 210,218.66 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 187,245 | 89,250 | 187,245 | 89,250 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 765,113 | 671,017 | 23,909.78 | 20,969.28 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,232,511 | 1,138,415 | 38,515.97 | 35,575.47 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 1,174,040,227 | 1,173,931,572 | 117,404.02 | 117,393.16 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 1,086,027,165 | 1,084,969,304 | 108,602.72 | 108,496.93 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 560,034,004 | 559,925,149 | 56,003.40 | 55,992.51 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 765,512,954 | 764,457,818 | 76,551.30 | 76,445.78 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,896,827 | 2,798,827 | 90,525.84 | 87,463.34 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 3,520,264 | 3,422,264 | 110,008.25 | 106,945.75 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 322,345 | 228,114 | 322,345 | 228,114 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 11,850,956 | 11,749,940 | 1,185.10 | 1,174.99 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 11,851,043 | 11,750,027 | 1,185.10 | 1,175.00 |
| set | stable | 10,000 | first | 1 / call | 1 | 322,746 | 228,515 | 322,746 | 228,515 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 11,840,258 | 11,739,242 | 1,184.03 | 1,173.92 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 11,900,349 | 11,799,333 | 1,190.03 | 1,179.93 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 1,141,785,583 | 1,141,676,572 | 114,178.56 | 114,167.66 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 763,870 | 669,774 | 23,870.94 | 20,930.44 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,231,012 | 1,136,916 | 38,469.12 | 35,528.62 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,899,441 | 2,801,473 | 90,607.53 | 87,546.03 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 3,518,725 | 3,420,757 | 109,960.16 | 106,898.66 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 603,156 | 505,074 | 603,156 | 505,074 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 568,713,972 | 568,605,949 | 56,871.40 | 56,860.59 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 761,785,568 | 760,748,204 | 76,178.56 | 76,074.82 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 188,218 | 94,132 | 188,218 | 94,132 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 600,281 | 506,050 | 18,758.78 | 15,814.06 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 11,960,936 | 11,859,920 | 1,196.09 | 1,185.99 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 422,050 | 327,819 | 13,189.06 | 10,244.34 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 683,459 | 589,228 | 21,358.09 | 18,413.38 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 12,315,139 | 12,214,497 | 1,231.51 | 1,221.45 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 511,668 | 417,437 | 15,989.62 | 13,044.91 |
| set | stable | 10,000 | last | 1 / call | 1 | 411,338 | 317,107 | 411,338 | 317,107 |
| set | stable | 10,000 | len | 1 / call | 1 | 188,227 | 94,141 | 188,227 | 94,141 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 436,225 | 336,257 | 436,225 | 336,257 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 6,733,791 | 6,635,698 | 210,430.97 | 207,365.56 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 6,666,842 | 6,568,749 | 208,338.81 | 205,273.41 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 956,543,129 | 954,455,609 | 95,654.31 | 95,445.56 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 411,719 | 317,488 | 411,719 | 317,488 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 680,455 | 586,224 | 21,264.22 | 18,319.50 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 678,760 | 584,591 | 21,211.25 | 18,268.47 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 678,301 | 584,132 | 21,196.91 | 18,254.12 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 678,300 | 584,131 | 21,196.88 | 18,254.09 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 183,351 | 89,265 | 183,351 | 89,265 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 2,285,441 | 2,187,473 | 71,420.03 | 68,358.53 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 6,669,635 | 6,571,667 | 208,426.09 | 205,364.59 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 1,101,180,402 | 1,100,178,959 | 110,118.04 | 110,017.90 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 2,284,907 | 2,186,939 | 71,403.34 | 68,341.84 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 6,673,069 | 6,575,101 | 208,533.41 | 205,471.91 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,954,468 | 2,856,500 | 92,327.12 | 89,265.62 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 3,547,244 | 3,449,276 | 110,851.38 | 107,789.88 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 19,590,711 | 19,489,695 | 1,959.07 | 1,948.97 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 421,247 | 327,016 | 13,163.97 | 10,219.25 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 510,497 | 416,266 | 15,953.03 | 13,008.31 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 1,847,790,092 | 1,847,681,451 | 184,779.01 | 184,768.15 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 2,193,525,773 | 2,191,401,982 | 109,676.29 | 109,570.10 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 419,320 | 325,089 | 419,320 | 325,089 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 110,051,438 | 109,950,808 | 1,100.51 | 1,099.51 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 419,302 | 325,071 | 419,302 | 325,071 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 110,051,418 | 109,950,788 | 1,100.51 | 1,099.51 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 21,355,528,363 | 21,345,927,262 | 213,555.28 | 213,459.27 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 7,485,729 | 7,387,647 | 233,929.03 | 230,863.97 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 187,245 | 89,250 | 187,245 | 89,250 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 987,172 | 893,076 | 30,849.12 | 27,908.62 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,587,032 | 1,492,936 | 49,594.75 | 46,654.25 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 13,827,102,993 | 13,826,993,734 | 138,271.03 | 138,269.94 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 12,735,453,717 | 12,725,059,284 | 127,354.54 | 127,250.59 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 6,748,278,988 | 6,748,169,411 | 67,482.79 | 67,481.69 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 8,906,559,893 | 8,896,197,176 | 89,065.60 | 88,961.97 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 3,550,327 | 3,452,327 | 110,947.72 | 107,885.22 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 4,375,333 | 4,277,333 | 136,729.16 | 133,666.66 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 419,268 | 325,037 | 419,268 | 325,037 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 109,851,300 | 109,750,670 | 1,098.51 | 1,097.51 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 109,851,387 | 109,750,757 | 1,098.51 | 1,097.51 |
| set | stable | 100,000 | first | 1 / call | 1 | 419,669 | 325,438 | 419,669 | 325,438 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 109,750,602 | 109,649,972 | 1,097.51 | 1,096.50 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 110,350,693 | 110,250,063 | 1,103.51 | 1,102.50 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 13,624,346,683 | 13,624,237,664 | 136,243.47 | 136,242.38 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 986,057 | 891,961 | 30,814.28 | 27,873.78 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,585,661 | 1,491,565 | 49,551.91 | 46,611.41 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 3,530,680 | 3,432,712 | 110,333.75 | 107,272.25 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 4,368,444 | 4,270,476 | 136,513.88 | 133,452.38 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 780,463 | 682,381 | 780,463 | 682,381 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 6,776,598,159 | 6,776,488,322 | 67,765.98 | 67,764.88 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 8,842,597,449 | 8,832,463,226 | 88,425.97 | 88,324.63 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 188,218 | 94,132 | 188,218 | 94,132 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 853,042 | 758,811 | 26,657.56 | 23,712.84 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 110,951,280 | 110,850,650 | 1,109.51 | 1,108.51 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 520,466 | 426,235 | 16,264.56 | 13,319.84 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 763,429 | 669,198 | 23,857.16 | 20,912.44 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 118,210,178 | 118,108,752 | 1,182.10 | 1,181.09 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 693,241 | 599,010 | 21,663.78 | 18,719.06 |
| set | stable | 100,000 | last | 1 / call | 1 | 589,159 | 494,928 | 589,159 | 494,928 |
| set | stable | 100,000 | len | 1 / call | 1 | 188,227 | 94,141 | 188,227 | 94,141 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 436,225 | 336,257 | 436,225 | 336,257 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 7,421,989 | 7,323,896 | 231,937.16 | 228,871.75 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 8,766,398 | 8,668,305 | 273,949.94 | 270,884.53 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 12,831,276,557 | 12,810,613,245 | 128,312.77 | 128,106.13 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 589,738 | 495,507 | 589,738 | 495,507 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 860,467 | 766,236 | 26,889.59 | 23,944.88 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 859,668 | 765,484 | 26,864.62 | 23,921.38 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 857,654 | 763,470 | 26,801.69 | 23,858.44 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 859,262 | 765,078 | 26,851.94 | 23,908.69 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 183,351 | 89,265 | 183,351 | 89,265 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 2,875,229 | 2,777,261 | 89,850.91 | 86,789.41 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 7,288,880 | 7,190,912 | 227,777.50 | 224,716 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 13,671,200,129 | 13,661,387,500 | 136,712.00 | 136,613.88 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 2,874,727 | 2,776,759 | 89,835.22 | 86,773.72 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 7,292,346 | 7,194,378 | 227,885.81 | 224,824.31 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 3,594,752 | 3,496,784 | 112,336 | 109,274.50 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 4,381,361 | 4,283,393 | 136,917.53 | 133,856.03 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 187,251,055 | 187,150,425 | 1,872.51 | 1,871.50 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 519,663 | 425,432 | 16,239.47 | 13,294.75 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 692,070 | 597,839 | 21,627.19 | 18,682.47 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 21,421,075,803 | 21,420,965,408 | 214,210.76 | 214,209.65 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 25,112,140,390 | 25,091,288,466 | 125,560.70 | 125,456.44 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| append-log | retained | 100 | append_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | append_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | first_position | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | next_position | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| append-log | retained | 100 | prune_before_budget256 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_noop | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 10,000 | append_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | append_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | first_position | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | next_position | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| append-log | retained | 10,000 | prune_before_budget256 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_noop | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 100,000 | append_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | append_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | first_position | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | next_position | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| append-log | retained | 100,000 | prune_before_budget256 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_noop | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100 | append_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | append_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | first_position | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | next_position | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 24,320 (4,352) |
| append-log | stable | 100 | prune_before_budget256 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_noop | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 10,000 | append_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | append_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | first_position | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | next_position | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 118,528 (98,560) |
| append-log | stable | 10,000 | prune_before_budget256 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_noop | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 100,000 | append_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | append_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | first_position | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | next_position | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 966,400 (946,432) |
| append-log | stable | 100,000 | prune_before_budget256 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_noop | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| blob | retained | 100 | append_byte | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | append_chunk16000 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 54,528 (16,384) |
| blob | retained | 100 | append_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | builder_stats | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk16000 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk4096 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_prefix64 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_middle128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_past_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish_idempotent | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,712 → 38,144 (18,432) |
| blob | retained | 100 | read_range_chunk_boundary128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_first64 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_middle128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_past_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | stats | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | append_byte | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | append_chunk16000 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 54,528 (16,384) |
| blob | retained | 10,000 | append_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | builder_stats | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_full_chunk16000 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_full_chunk4096 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_prefix64 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_middle128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_past_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | finish | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | finish_idempotent | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,712 → 38,144 (18,432) |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_first64 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_middle128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_past_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | stats | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100,000 | append_byte | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | append_chunk16000 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 152,832 (16,384) |
| blob | retained | 100,000 | append_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | builder_stats | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_full_chunk16000 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_full_chunk4096 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_prefix64 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_middle128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_past_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | finish | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | finish_idempotent | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,712 → 136,448 (116,736) |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_first64 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_middle128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_past_eof | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | stats | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100 | append_byte | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | append_chunk16000 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 54,528 (16,384) |
| blob | stable | 100 | append_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | builder_stats | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk16000 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk4096 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_prefix64 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_middle128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_past_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish_idempotent | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,712 → 38,144 (18,432) |
| blob | stable | 100 | read_range_chunk_boundary128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_first64 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_middle128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_past_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | stats | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | append_byte | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | append_chunk16000 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 54,528 (16,384) |
| blob | stable | 10,000 | append_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | builder_stats | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_full_chunk16000 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_full_chunk4096 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_prefix64 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_middle128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_past_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | finish | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | finish_idempotent | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,712 → 38,144 (18,432) |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_first64 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_middle128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_past_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | stats | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100,000 | append_byte | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | append_chunk16000 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 152,832 (16,384) |
| blob | stable | 100,000 | append_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | builder_stats | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_full_chunk16000 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_full_chunk4096 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_prefix64 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_middle128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_past_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | finish | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | finish_idempotent | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,712 → 136,448 (116,736) |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_first64 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_middle128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_past_eof | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | stats | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 136,448 → 136,448 (0) |
| cell | retained | 100 | edit_each_byte | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | get | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,200 → 19,456 (256) |
| cell | retained | 100 | replace_grow | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,712 (256) |
| cell | retained | 100 | replace_same_size | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,200 (-256) |
| cell | retained | 100 | set_grow | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,712 (256) |
| cell | retained | 100 | set_same_size | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_shrink | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 10,000 | edit_each_byte | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | get | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,200 → 51,968 (32,768) |
| cell | retained | 10,000 | replace_grow | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | replace_same_size | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 51,968 → 19,200 (-32,768) |
| cell | retained | 10,000 | set_grow | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_same_size | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_shrink | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 100,000 | edit_each_byte | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | get | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,200 → 281,344 (262,144) |
| cell | retained | 100,000 | replace_grow | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | replace_same_size | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 281,344 → 19,200 (-262,144) |
| cell | retained | 100,000 | set_grow | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_same_size | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_shrink | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100 | edit_each_byte | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | get | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,200 → 19,456 (256) |
| cell | stable | 100 | replace_grow | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,712 (256) |
| cell | stable | 100 | replace_same_size | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,200 (-256) |
| cell | stable | 100 | set_grow | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,712 (256) |
| cell | stable | 100 | set_same_size | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_shrink | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 10,000 | edit_each_byte | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | get | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,200 → 51,968 (32,768) |
| cell | stable | 10,000 | replace_grow | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | replace_same_size | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 51,968 → 19,200 (-32,768) |
| cell | stable | 10,000 | set_grow | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_same_size | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_shrink | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 51,968 → 51,968 (0) |
| cell | stable | 100,000 | edit_each_byte | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | get | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,200 → 281,344 (262,144) |
| cell | stable | 100,000 | replace_grow | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | replace_same_size | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 281,344 → 19,200 (-262,144) |
| cell | stable | 100,000 | set_grow | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_same_size | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_shrink | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 281,344 → 281,344 (0) |
| deque | retained | 100 | back | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | front | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| deque | retained | 100 | push_back_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_back_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget256 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 10,000 | back | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | front | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_back_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_back_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_front_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| deque | retained | 10,000 | push_back_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_back_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_front_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_budget256 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 100,000 | back | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | front | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| deque | retained | 100,000 | push_back_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_back_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget256 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100 | back | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | front | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 24,320 (4,352) |
| deque | stable | 100 | push_back_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_back_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget256 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| deque | stable | 10,000 | back | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | front | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_back_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_back_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_front_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 118,528 (98,560) |
| deque | stable | 10,000 | push_back_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_back_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_front_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_budget256 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| deque | stable | 100,000 | back | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | front | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 966,400 (946,432) |
| deque | stable | 100,000 | push_back_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_back_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget256 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100 | capacity | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | next_sequence | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | oldest_sequence | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| history-ring | retained | 100 | push_overwrite_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | push_overwrite_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 10,000 | capacity | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | next_sequence | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | oldest_sequence | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | push_overwrite_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 100,000 | capacity | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | next_sequence | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | oldest_sequence | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | push_overwrite_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100 | capacity | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | next_sequence | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | oldest_sequence | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 24,320 (4,352) |
| history-ring | stable | 100 | push_overwrite_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | push_overwrite_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 10,000 | capacity | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | next_sequence | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | oldest_sequence | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 118,528 (98,560) |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | push_overwrite_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 100,000 | capacity | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_all_false | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_all_true | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_any_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_any_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_find_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_from_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_from_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_read_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_remaining | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_size_hint | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_try_next32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | next_sequence | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | oldest_sequence | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,968 → 966,400 (946,432) |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | push_overwrite_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_end | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_middle32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_tail32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 966,400 → 966,400 (0) |
| map | retained | 100 | all_false_first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | all_true_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | any_first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | any_miss_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | clear_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 20,224 (-8,192) |
| map | retained | 100 | clear_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 25,600 (-2,816) |
| map | retained | 100 | collect_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | contains_key_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | contains_key_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | copied | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 39,424 (11,008) |
| map | retained | 100 | copy_into_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 39,424 (10,496) |
| map | retained | 100 | cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | edit_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | edit_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | extend_existing32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | extend_mixed32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,928 (512) |
| map | retained | 100 | extend_new32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 31,488 (3,072) |
| map | retained | 100 | filter_map_half | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 34,816 (6,400) |
| map | retained | 100 | filter_map_into_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 34,816 (5,888) |
| map | retained | 100 | find_first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | find_last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | find_miss_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | fold | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | for_each | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | from_iter | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 38,144 (9,728) |
| map | retained | 100 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | get_key_value_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | get_key_value_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | insert_existing_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | insert_new_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_rev_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_rev_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_rev_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | new | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,928 (512) |
| map | retained | 100 | pop_first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | pop_last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,712 → 28,416 (8,704) |
| map | retained | 100 | put_existing_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | put_new_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | read_keys_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | read_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | read_page_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | read_page_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | remove_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | remove_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | replace_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | replace_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | retain_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 25,600 (-2,816) |
| map | retained | 100 | retain_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 26,880 (-1,536) |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | storage | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | swap_existing_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | swap_new_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | take_entry_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | take_entry_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | take_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | take_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | try_extend_new32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 31,488 (3,072) |
| map | retained | 100 | try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | try_fold_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | upsert_existing_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | upsert_new_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | values_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | values_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 10,000 | all_false_first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | all_true_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | any_first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | any_miss_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | clear_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 20,224 (-700,672) |
| map | retained | 10,000 | clear_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 719,360 (-1,536) |
| map | retained | 10,000 | collect_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | contains_key_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | contains_key_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | copied | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 720,896 → 1,720,320 (999,424) |
| map | retained | 10,000 | copy_into_all_bounded1024 | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 721,408 → 1,720,320 (998,912) |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | edit_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | edit_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | extend_existing32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | extend_mixed32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 721,152 (256) |
| map | retained | 10,000 | extend_new32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 723,968 (3,072) |
| map | retained | 10,000 | filter_map_half | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 720,896 → 1,220,608 (499,712) |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 721,408 → 1,220,608 (499,200) |
| map | retained | 10,000 | find_first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | find_last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | find_middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | find_miss_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | fold | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | for_each | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | from_iter | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 720,896 → 1,720,064 (999,168) |
| map | retained | 10,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | get_key_value_hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | get_key_value_miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | insert_existing_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | insert_new_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 721,152 (256) |
| map | retained | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | iter_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | iter_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | iter_rev_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | iter_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | keys_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | keys_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | keys_range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | keys_rev_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | keys_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | new | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 721,408 (512) |
| map | retained | 10,000 | pop_first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | pop_last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,712 → 720,896 (701,184) |
| map | retained | 10,000 | put_existing_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | put_new_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 721,152 (256) |
| map | retained | 10,000 | range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | read_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | read_page_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | remove_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | remove_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | replace_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | replace_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | retain_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 435,456 (-285,440) |
| map | retained | 10,000 | retain_budget32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | storage | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | swap_existing_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | swap_new_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 721,152 (256) |
| map | retained | 10,000 | take_entry_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | take_entry_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | take_hit_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | take_miss_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | try_extend_new32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 723,968 (3,072) |
| map | retained | 10,000 | try_fold_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | try_fold_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | upsert_existing_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | upsert_new_single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 721,152 (256) |
| map | retained | 10,000 | values_full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | values_prefix32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 10,000 | values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 720,896 → 720,896 (0) |
| map | retained | 100,000 | all_false_first | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | all_true_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | any_first | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | any_miss_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | clear_all_bounded1024 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 20,224 (-6,870,272) |
| map | retained | 100,000 | clear_budget32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,887,680 (-2,816) |
| map | retained | 100,000 | collect_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | contains_key_hit | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | contains_key_miss | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | copied | 24,248,320 → 34,865,152 (10,616,832) | 65,536 → 65,536 (0) | 6,890,496 → 16,888,320 (9,997,824) |
| map | retained | 100,000 | copy_into_all_bounded1024 | 24,248,320 → 34,865,152 (10,616,832) | 65,536 → 65,536 (0) | 6,891,008 → 16,888,320 (9,997,312) |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | cursor_values_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | edit_hit_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | edit_miss_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | extend_existing32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | extend_mixed32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | extend_new32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,892,032 (1,536) |
| map | retained | 100,000 | filter_map_half | 24,248,320 → 29,556,736 (5,308,416) | 65,536 → 65,536 (0) | 6,890,496 → 11,888,640 (4,998,144) |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 24,248,320 → 29,556,736 (5,308,416) | 65,536 → 65,536 (0) | 6,891,008 → 11,888,640 (4,997,632) |
| map | retained | 100,000 | find_first | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | find_last | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | find_middle | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | find_miss_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | first | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | fold | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | for_each | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | from_iter | 24,248,320 → 34,865,152 (10,616,832) | 65,536 → 65,536 (0) | 6,890,496 → 16,886,272 (9,995,776) |
| map | retained | 100,000 | get_hit_batch32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | get_hit_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | get_key_value_hit | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | get_key_value_miss | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | get_miss_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | insert_existing_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | insert_new_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | is_empty | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | iter_from_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | iter_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | iter_prefix32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | iter_rev_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | iter_rev_prefix32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | keys_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | keys_prefix32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | keys_range_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | keys_rev_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | keys_rev_prefix32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | last | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | len | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | new | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,891,008 (512) |
| map | retained | 100,000 | pop_first | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | pop_last | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | populate | 17,891,328 → 24,248,320 (6,356,992) | 65,536 → 65,536 (0) | 19,712 → 6,890,496 (6,870,784) |
| map | retained | 100,000 | put_existing_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | put_new_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | range_rev_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | range_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | read_keys_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | read_page_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | remove_hit_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | remove_miss_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | replace_hit_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | replace_miss_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | retain_all_bounded1024 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 4,168,448 (-2,722,048) |
| map | retained | 100,000 | retain_budget32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,889,216 (-1,280) |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | storage | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | swap_existing_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | swap_new_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | take_entry_hit_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | take_entry_miss_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | take_hit_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | take_miss_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | try_extend_new32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,892,032 (1,536) |
| map | retained | 100,000 | try_fold_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | try_fold_prefix32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | try_next_key_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | try_next_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | upsert_existing_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | upsert_new_single | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | values_full | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | values_prefix32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | retained | 100,000 | values_try_next_seek75_page32 | 24,248,320 → 24,248,320 (0) | 65,536 → 65,536 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100 | all_false_first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | all_true_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | any_first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | any_miss_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | clear_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 20,224 (-8,192) |
| map | stable | 100 | clear_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 25,600 (-2,816) |
| map | stable | 100 | collect_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | contains_key_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | contains_key_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | copied | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 39,424 (11,008) |
| map | stable | 100 | copy_into_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 39,424 (10,496) |
| map | stable | 100 | cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | edit_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | edit_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | extend_existing32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | extend_mixed32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,928 (512) |
| map | stable | 100 | extend_new32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 31,488 (3,072) |
| map | stable | 100 | filter_map_half | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 34,816 (6,400) |
| map | stable | 100 | filter_map_into_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 34,816 (5,888) |
| map | stable | 100 | find_first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | find_last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | find_miss_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | fold | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | for_each | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | from_iter | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 38,144 (9,728) |
| map | stable | 100 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | get_key_value_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | get_key_value_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | insert_existing_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | insert_new_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_rev_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_rev_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_rev_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | new | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,928 (512) |
| map | stable | 100 | pop_first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | pop_last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,712 → 28,416 (8,704) |
| map | stable | 100 | put_existing_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | put_new_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | read_keys_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | read_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | read_page_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | read_page_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | remove_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | remove_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | replace_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | replace_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | retain_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 25,600 (-2,816) |
| map | stable | 100 | retain_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 26,880 (-1,536) |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | storage | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | swap_existing_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | swap_new_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | take_entry_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | take_entry_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | take_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | take_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | try_extend_new32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 31,488 (3,072) |
| map | stable | 100 | try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | try_fold_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | upsert_existing_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | upsert_new_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | values_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | values_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,416 → 28,416 (0) |
| map | stable | 10,000 | all_false_first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | all_true_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | any_first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | any_miss_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | clear_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 20,224 (-700,672) |
| map | stable | 10,000 | clear_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 719,360 (-1,536) |
| map | stable | 10,000 | collect_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | contains_key_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | contains_key_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | copied | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 720,896 → 1,720,320 (999,424) |
| map | stable | 10,000 | copy_into_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 721,408 → 1,720,320 (998,912) |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | edit_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | edit_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | extend_existing32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | extend_mixed32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 721,152 (256) |
| map | stable | 10,000 | extend_new32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 723,968 (3,072) |
| map | stable | 10,000 | filter_map_half | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 720,896 → 1,220,608 (499,712) |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 721,408 → 1,220,608 (499,200) |
| map | stable | 10,000 | find_first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | find_last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | find_middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | find_miss_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | fold | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | for_each | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | from_iter | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 720,896 → 1,720,064 (999,168) |
| map | stable | 10,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | get_key_value_hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | get_key_value_miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | insert_existing_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | insert_new_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 721,152 (256) |
| map | stable | 10,000 | is_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | iter_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | iter_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | iter_rev_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | iter_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | keys_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | keys_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | keys_range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | keys_rev_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | keys_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | new | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 721,408 (512) |
| map | stable | 10,000 | pop_first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | pop_last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,712 → 720,896 (701,184) |
| map | stable | 10,000 | put_existing_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | put_new_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 721,152 (256) |
| map | stable | 10,000 | range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | read_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | read_page_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | remove_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | remove_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | replace_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | replace_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | retain_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 435,456 (-285,440) |
| map | stable | 10,000 | retain_budget32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | storage | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | swap_existing_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | swap_new_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 721,152 (256) |
| map | stable | 10,000 | take_entry_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | take_entry_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | take_hit_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | take_miss_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | try_extend_new32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 723,968 (3,072) |
| map | stable | 10,000 | try_fold_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | try_fold_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | upsert_existing_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | upsert_new_single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 721,152 (256) |
| map | stable | 10,000 | values_full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | values_prefix32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 10,000 | values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 720,896 → 720,896 (0) |
| map | stable | 100,000 | all_false_first | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | all_true_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | any_first | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | any_miss_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | clear_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 20,224 (-6,870,272) |
| map | stable | 100,000 | clear_budget32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,887,680 (-2,816) |
| map | stable | 100,000 | collect_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | contains_key_hit | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | contains_key_miss | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | copied | 17,891,328 → 17,891,328 (0) | 7,471,104 → 18,087,936 (10,616,832) | 6,890,496 → 16,888,320 (9,997,824) |
| map | stable | 100,000 | copy_into_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 18,087,936 (10,616,832) | 6,891,008 → 16,888,320 (9,997,312) |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | edit_hit_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | edit_miss_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | extend_existing32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | extend_mixed32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | extend_new32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,892,032 (1,536) |
| map | stable | 100,000 | filter_map_half | 17,891,328 → 17,891,328 (0) | 7,471,104 → 12,779,520 (5,308,416) | 6,890,496 → 11,888,640 (4,998,144) |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 12,779,520 (5,308,416) | 6,891,008 → 11,888,640 (4,997,632) |
| map | stable | 100,000 | find_first | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | find_last | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | find_middle | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | find_miss_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | first | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | fold | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | for_each | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | from_iter | 17,891,328 → 17,891,328 (0) | 7,471,104 → 18,087,936 (10,616,832) | 6,890,496 → 16,886,272 (9,995,776) |
| map | stable | 100,000 | get_hit_batch32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | get_hit_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | get_key_value_hit | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | get_key_value_miss | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | get_miss_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | insert_existing_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | insert_new_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | is_empty | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | iter_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | iter_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | iter_prefix32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | iter_rev_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | iter_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | keys_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | keys_prefix32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | keys_range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | keys_rev_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | keys_rev_prefix32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | last | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | len | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | new | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,891,008 (512) |
| map | stable | 100,000 | pop_first | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | pop_last | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 7,471,104 (6,356,992) | 19,712 → 6,890,496 (6,870,784) |
| map | stable | 100,000 | put_existing_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | put_new_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | range_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | range_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | read_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | read_page_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | remove_hit_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | remove_miss_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | replace_hit_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | replace_miss_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | retain_all_bounded1024 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 4,168,448 (-2,722,048) |
| map | stable | 100,000 | retain_budget32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,889,216 (-1,280) |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | storage | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | swap_existing_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | swap_new_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | take_entry_hit_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | take_entry_miss_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | take_hit_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | take_miss_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | try_extend_new32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,892,032 (1,536) |
| map | stable | 100,000 | try_fold_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | try_fold_prefix32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | try_next_key_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | upsert_existing_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | upsert_new_single | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | values_full | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | values_prefix32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| map | stable | 100,000 | values_try_next_seek75_page32 | 17,891,328 → 17,891,328 (0) | 7,471,104 → 7,471,104 (0) | 6,890,496 → 6,890,496 (0) |
| node-store | retained | 100 | contains-batch | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | contains-missing | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 29,184 → 29,184 (0) |
| node-store | retained | 100 | contains-single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | edit-batch | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | edit-single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | get-batch | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | get-missing | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 29,184 → 29,184 (0) |
| node-store | retained | 100 | get-single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | ids-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | ids-try-next | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | insert-batch | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 33,792 (3,072) |
| node-store | retained | 100 | insert-single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,976 (256) |
| node-store | retained | 100 | is-empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-from-after-last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-from-middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-ids-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-try-next | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-try-next-id | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 20,224 → 30,720 (10,496) |
| node-store | retained | 100 | remove-batch | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 26,368 (-4,352) |
| node-store | retained | 100 | remove-missing | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 29,184 → 29,184 (0) |
| node-store | retained | 100 | remove-single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 29,184 (-1,536) |
| node-store | retained | 100 | scan-after-last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-after-removed | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 29,184 → 29,184 (0) |
| node-store | retained | 100 | scan-middle | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-pages-256 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-pages-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-prefix | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-zero | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 10,000 | contains-batch | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | contains-missing | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | retained | 10,000 | contains-single | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | edit-batch | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | edit-single | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | get-batch | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | get-missing | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | retained | 10,000 | get-single | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | ids-full | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | ids-try-next | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | insert-batch | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,022,208 (3,072) |
| node-store | retained | 10,000 | insert-single | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,020,416 (1,280) |
| node-store | retained | 10,000 | is-empty | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-from-after-last | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-from-middle | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-full | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-ids-full | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-try-next | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-try-next-id | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | len | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | populate | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 20,224 → 1,019,136 (998,912) |
| node-store | retained | 10,000 | remove-batch | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 953,088 (-66,048) |
| node-store | retained | 10,000 | remove-missing | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | retained | 10,000 | remove-single | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,016,576 (-2,560) |
| node-store | retained | 10,000 | scan-after-last | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-after-removed | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | retained | 10,000 | scan-middle | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-pages-256 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-pages-32 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-prefix | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-zero | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 100,000 | contains-batch | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | contains-missing | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | retained | 100,000 | contains-single | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | edit-batch | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | edit-single | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | get-batch | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | get-missing | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | retained | 100,000 | get-single | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | ids-full | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | ids-try-next | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | insert-batch | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,020,608 (3,072) |
| node-store | retained | 100,000 | insert-single | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,018,816 (1,280) |
| node-store | retained | 100,000 | is-empty | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-from-after-last | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-from-middle | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-full | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-ids-full | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-try-next | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-try-next-id | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | len | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | populate | 17,891,328 → 27,459,584 (9,568,256) | 65,536 → 65,536 (0) | 20,224 → 10,017,536 (9,997,312) |
| node-store | retained | 100,000 | remove-batch | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 9,928,960 (-88,576) |
| node-store | retained | 100,000 | remove-missing | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | retained | 100,000 | remove-single | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,013,952 (-3,584) |
| node-store | retained | 100,000 | scan-after-last | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-after-removed | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | retained | 100,000 | scan-middle | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-pages-256 | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-pages-32 | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-prefix | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-zero | 27,459,584 → 27,459,584 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100 | contains-batch | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | contains-missing | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 29,184 → 29,184 (0) |
| node-store | stable | 100 | contains-single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | edit-batch | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | edit-single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | get-batch | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | get-missing | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 29,184 → 29,184 (0) |
| node-store | stable | 100 | get-single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | ids-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | ids-try-next | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | insert-batch | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 33,792 (3,072) |
| node-store | stable | 100 | insert-single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,976 (256) |
| node-store | stable | 100 | is-empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-from-after-last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-from-middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-ids-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-try-next | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-try-next-id | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 20,224 → 30,720 (10,496) |
| node-store | stable | 100 | remove-batch | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 26,368 (-4,352) |
| node-store | stable | 100 | remove-missing | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 29,184 → 29,184 (0) |
| node-store | stable | 100 | remove-single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 29,184 (-1,536) |
| node-store | stable | 100 | scan-after-last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-after-removed | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 29,184 → 29,184 (0) |
| node-store | stable | 100 | scan-middle | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-pages-256 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-pages-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-prefix | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-zero | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 10,000 | contains-batch | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | contains-missing | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | stable | 10,000 | contains-single | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | edit-batch | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | edit-single | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | get-batch | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | get-missing | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | stable | 10,000 | get-single | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | ids-full | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | ids-try-next | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | insert-batch | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,022,208 (3,072) |
| node-store | stable | 10,000 | insert-single | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,020,416 (1,280) |
| node-store | stable | 10,000 | is-empty | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-from-after-last | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-from-middle | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-full | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-ids-full | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-try-next | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-try-next-id | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | len | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 20,224 → 1,019,136 (998,912) |
| node-store | stable | 10,000 | remove-batch | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 953,088 (-66,048) |
| node-store | stable | 10,000 | remove-missing | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | stable | 10,000 | remove-single | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,016,576 (-2,560) |
| node-store | stable | 10,000 | scan-after-last | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-after-removed | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | stable | 10,000 | scan-middle | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-pages-256 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-pages-32 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-prefix | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-zero | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 100,000 | contains-batch | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | contains-missing | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | stable | 100,000 | contains-single | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | edit-batch | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | edit-single | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | get-batch | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | get-missing | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | stable | 100,000 | get-single | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | ids-full | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | ids-try-next | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | insert-batch | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,020,608 (3,072) |
| node-store | stable | 100,000 | insert-single | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,018,816 (1,280) |
| node-store | stable | 100,000 | is-empty | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-from-after-last | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-from-middle | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-full | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-ids-full | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-try-next | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-try-next-id | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | len | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 10,682,368 (9,568,256) | 20,224 → 10,017,536 (9,997,312) |
| node-store | stable | 100,000 | remove-batch | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 9,928,960 (-88,576) |
| node-store | stable | 100,000 | remove-missing | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | stable | 100,000 | remove-single | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,013,952 (-3,584) |
| node-store | stable | 100,000 | scan-after-last | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-after-removed | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | stable | 100,000 | scan-middle | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-pages-256 | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-pages-32 | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-prefix | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-zero | 17,891,328 → 17,891,328 (0) | 10,682,368 → 10,682,368 (0) | 10,017,536 → 10,017,536 (0) |
| rtree | retained | 100 | insert-batch | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 33,024 (4,096) |
| rtree | retained | 100 | insert-duplicate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 29,952 (1,024) |
| rtree | retained | 100 | insert-single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | is-empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,712 → 28,928 (9,216) |
| rtree | retained | 100 | remove-batch | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 27,904 (-1,024) |
| rtree | retained | 100 | remove-budget-4096 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-budget-65536 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing-budget-1 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-single | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-boundary | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-page-node-budget | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-1 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-128 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-8 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-1 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-256 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-hit | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-window | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 10,000 | insert-batch | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | retained | 10,000 | insert-duplicate | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | insert-single | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | is-empty | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | len | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | populate | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 19,712 → 1,105,152 (1,085,440) |
| rtree | retained | 10,000 | remove-batch | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | retained | 10,000 | remove-budget-4096 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-budget-65536 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing-budget-1 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-single | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-boundary | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-page-node-budget | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-1 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-128 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-8 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-1 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-256 | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-hit | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-miss | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-window | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 100,000 | insert-batch | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | retained | 100,000 | insert-duplicate | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | retained | 100,000 | insert-single | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | is-empty | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | len | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | populate | 17,891,328 → 28,508,160 (10,616,832) | 65,536 → 65,536 (0) | 19,712 → 10,848,000 (10,828,288) |
| rtree | retained | 100,000 | remove-batch | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | retained | 100,000 | remove-budget-4096 | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-budget-65536 | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing-budget-1 | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-single | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-boundary | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-page-node-budget | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-1 | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-128 | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-8 | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-1 | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-256 | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-hit | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-miss | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-window | 28,508,160 → 28,508,160 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100 | insert-batch | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 33,024 (4,096) |
| rtree | stable | 100 | insert-duplicate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 29,952 (1,024) |
| rtree | stable | 100 | insert-single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | is-empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,712 → 28,928 (9,216) |
| rtree | stable | 100 | remove-batch | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 27,904 (-1,024) |
| rtree | stable | 100 | remove-budget-4096 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-budget-65536 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing-budget-1 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-single | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-boundary | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-page-node-budget | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-1 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-128 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-8 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-1 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-256 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-hit | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-window | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 10,000 | insert-batch | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | stable | 10,000 | insert-duplicate | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | insert-single | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | is-empty | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | len | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 19,712 → 1,105,152 (1,085,440) |
| rtree | stable | 10,000 | remove-batch | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | stable | 10,000 | remove-budget-4096 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-budget-65536 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing-budget-1 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-single | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-boundary | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-page-node-budget | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-1 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-128 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-8 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-1 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-256 | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-hit | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-miss | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-window | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 100,000 | insert-batch | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | stable | 100,000 | insert-duplicate | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | stable | 100,000 | insert-single | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | is-empty | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | len | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 11,730,944 (10,616,832) | 19,712 → 10,848,000 (10,828,288) |
| rtree | stable | 100,000 | remove-batch | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | stable | 100,000 | remove-budget-4096 | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-budget-65536 | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing-budget-1 | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-single | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-boundary | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-page-node-budget | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-1 | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-128 | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-8 | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-1 | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-256 | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-hit | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-miss | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-window | 17,891,328 → 17,891,328 (0) | 11,730,944 → 11,730,944 (0) | 10,848,000 → 10,848,000 (0) |
| set | retained | 100 | all-false-first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | all-true-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | any-first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | any-miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | clear-full-bounded | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 20,480 (-6,144) |
| set | retained | 100 | clear-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 25,600 (-1,024) |
| set | retained | 100 | clear-zero | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | contains-hit-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | contains-miss-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | copied-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 34,560 (7,936) |
| set | retained | 100 | copy-into-full-bounded | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 27,136 → 34,560 (7,424) |
| set | retained | 100 | difference-half-overlap | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 34,048 → 38,912 (4,864) |
| set | retained | 100 | difference-into-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 34,560 → 38,912 (4,352) |
| set | retained | 100 | extend-existing-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | extend-new-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 28,672 (2,048) |
| set | retained | 100 | find-first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | find-last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | find-miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | fold-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | for-each-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | from-iter-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 34,560 (7,936) |
| set | retained | 100 | get-hit-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | get-miss-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | insert-existing-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | insert-new-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 28,672 (2,048) |
| set | retained | 100 | insert-new-one | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | intersection-half-overlap | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 34,048 → 38,912 (4,864) |
| set | retained | 100 | intersection-into-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 34,560 → 38,912 (4,352) |
| set | retained | 100 | is-empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-reverse-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-reverse-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | new-empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 27,136 (512) |
| set | retained | 100 | pop-first-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 25,600 (-1,024) |
| set | retained | 100 | pop-last-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 24,576 (-2,048) |
| set | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 20,224 → 26,624 (6,400) |
| set | retained | 100 | range-empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | range-middle-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | range-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | read-page-middle-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | read-page-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | read-page-zero | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | remove-miss-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | remove-present-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 25,600 (-1,024) |
| set | retained | 100 | retain-even-full-bounded | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 24,576 (-2,048) |
| set | retained | 100 | take-miss-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | take-present-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 25,600 (-1,024) |
| set | retained | 100 | try-extend-existing-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | try-extend-new-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 28,672 (2,048) |
| set | retained | 100 | try-fold-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | try-next-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | try-next-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | union-half-overlap | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 34,048 → 45,056 (11,008) |
| set | retained | 100 | union-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 34,560 → 45,056 (10,496) |
| set | retained | 10,000 | all-false-first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | all-true-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | any-first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | any-miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | clear-full-bounded | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 20,480 (-467,968) |
| set | retained | 10,000 | clear-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 486,400 (-2,048) |
| set | retained | 10,000 | clear-zero | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | contains-hit-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | contains-miss-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | copied-full | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 488,448 → 1,168,128 (679,680) |
| set | retained | 10,000 | copy-into-full-bounded | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 488,960 → 1,168,128 (679,168) |
| set | retained | 10,000 | difference-half-overlap | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,167,616 → 1,507,328 (339,712) |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,168,128 → 1,507,328 (339,200) |
| set | retained | 10,000 | extend-existing-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | extend-new-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 490,496 (2,048) |
| set | retained | 10,000 | find-first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | find-last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | find-miss | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | first | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | fold-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | for-each-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | from-iter-full | 17,891,328 → 18,939,904 (1,048,576) | 65,536 → 65,536 (0) | 488,448 → 1,168,128 (679,680) |
| set | retained | 10,000 | get-hit-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | get-miss-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | insert-existing-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | insert-new-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 490,496 (2,048) |
| set | retained | 10,000 | insert-new-one | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | intersection-half-overlap | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,167,616 → 1,507,328 (339,712) |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 18,939,904 → 18,939,904 (0) | 65,536 → 65,536 (0) | 1,168,128 → 1,507,328 (339,200) |
| set | retained | 10,000 | is-empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-reverse-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | last | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | len | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | new-empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,960 (512) |
| set | retained | 10,000 | pop-first-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 486,400 (-2,048) |
| set | retained | 10,000 | pop-last-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 487,424 (-1,024) |
| set | retained | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 20,224 → 488,448 (468,224) |
| set | retained | 10,000 | range-empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | range-middle-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | range-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | read-page-middle-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | read-page-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | read-page-zero | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | remove-miss-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | remove-present-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 486,400 (-2,048) |
| set | retained | 10,000 | retain-even-full-bounded | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 304,128 (-184,320) |
| set | retained | 10,000 | take-miss-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | take-present-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 486,400 (-2,048) |
| set | retained | 10,000 | try-extend-existing-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | try-extend-new-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 490,496 (2,048) |
| set | retained | 10,000 | try-fold-full | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | try-next-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | union-half-overlap | 18,939,904 → 19,988,480 (1,048,576) | 65,536 → 65,536 (0) | 1,167,616 → 2,188,288 (1,020,672) |
| set | retained | 10,000 | union-half-overlap-bounded | 18,939,904 → 19,988,480 (1,048,576) | 65,536 → 65,536 (0) | 1,168,128 → 2,188,288 (1,020,160) |
| set | retained | 100,000 | all-false-first | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | all-true-full | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | any-first | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | any-miss | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | clear-full-bounded | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 20,480 (-4,747,264) |
| set | retained | 100,000 | clear-prefix-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | clear-zero | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | contains-hit-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | contains-miss-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | copied-full | 22,151,168 → 29,556,736 (7,405,568) | 65,536 → 65,536 (0) | 4,767,744 → 11,565,824 (6,798,080) |
| set | retained | 100,000 | copy-into-full-bounded | 22,151,168 → 29,556,736 (7,405,568) | 65,536 → 65,536 (0) | 4,768,256 → 11,565,824 (6,797,568) |
| set | retained | 100,000 | difference-half-overlap | 29,556,736 → 32,768,000 (3,211,264) | 65,536 → 65,536 (0) | 11,565,312 → 14,963,712 (3,398,400) |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 29,556,736 → 32,768,000 (3,211,264) | 65,536 → 65,536 (0) | 11,565,824 → 14,963,712 (3,397,888) |
| set | retained | 100,000 | extend-existing-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | extend-new-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | retained | 100,000 | find-first | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | find-last | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | find-miss | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | first | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | fold-full | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | for-each-full | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | from-iter-full | 22,151,168 → 29,556,736 (7,405,568) | 65,536 → 65,536 (0) | 4,767,744 → 11,565,824 (6,798,080) |
| set | retained | 100,000 | get-hit-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | get-miss-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | insert-existing-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | insert-new-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | retained | 100,000 | insert-new-one | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | intersection-half-overlap | 29,556,736 → 32,768,000 (3,211,264) | 65,536 → 65,536 (0) | 11,565,312 → 14,963,712 (3,398,400) |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 29,556,736 → 32,768,000 (3,211,264) | 65,536 → 65,536 (0) | 11,565,824 → 14,963,712 (3,397,888) |
| set | retained | 100,000 | is-empty | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-from-75pct-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-full | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-prefix-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-reverse-full | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-reverse-prefix-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | last | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | len | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | new-empty | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,768,256 (512) |
| set | retained | 100,000 | pop-first-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | pop-last-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | populate | 17,891,328 → 22,151,168 (4,259,840) | 65,536 → 65,536 (0) | 20,224 → 4,767,744 (4,747,520) |
| set | retained | 100,000 | range-empty | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | range-middle-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | range-reverse-middle-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | read-page-middle-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | read-page-reverse-middle-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | read-page-zero | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | remove-miss-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | remove-present-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | retain-even-full-bounded | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 2,883,584 (-1,884,160) |
| set | retained | 100,000 | take-miss-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | take-present-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | try-extend-existing-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | try-extend-new-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | retained | 100,000 | try-fold-full | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | try-next-prefix-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 22,151,168 → 22,151,168 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | union-half-overlap | 29,556,736 → 39,124,992 (9,568,256) | 65,536 → 65,536 (0) | 11,565,312 → 21,763,072 (10,197,760) |
| set | retained | 100,000 | union-half-overlap-bounded | 29,556,736 → 39,124,992 (9,568,256) | 65,536 → 65,536 (0) | 11,565,824 → 21,763,072 (10,197,248) |
| set | stable | 100 | all-false-first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | all-true-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | any-first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | any-miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | clear-full-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 20,480 (-6,144) |
| set | stable | 100 | clear-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 25,600 (-1,024) |
| set | stable | 100 | clear-zero | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | contains-hit-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | contains-miss-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | copied-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 34,560 (7,936) |
| set | stable | 100 | copy-into-full-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 27,136 → 34,560 (7,424) |
| set | stable | 100 | difference-half-overlap | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 34,048 → 38,912 (4,864) |
| set | stable | 100 | difference-into-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 34,560 → 38,912 (4,352) |
| set | stable | 100 | extend-existing-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | extend-new-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 28,672 (2,048) |
| set | stable | 100 | find-first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | find-last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | find-miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | fold-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | for-each-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | from-iter-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 34,560 (7,936) |
| set | stable | 100 | get-hit-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | get-miss-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | insert-existing-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | insert-new-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 28,672 (2,048) |
| set | stable | 100 | insert-new-one | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | intersection-half-overlap | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 34,048 → 38,912 (4,864) |
| set | stable | 100 | intersection-into-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 34,560 → 38,912 (4,352) |
| set | stable | 100 | is-empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-reverse-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-reverse-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | new-empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 27,136 (512) |
| set | stable | 100 | pop-first-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 25,600 (-1,024) |
| set | stable | 100 | pop-last-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 24,576 (-2,048) |
| set | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 20,224 → 26,624 (6,400) |
| set | stable | 100 | range-empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | range-middle-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | range-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | read-page-middle-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | read-page-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | read-page-zero | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | remove-miss-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | remove-present-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 25,600 (-1,024) |
| set | stable | 100 | retain-even-full-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 24,576 (-2,048) |
| set | stable | 100 | take-miss-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | take-present-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 25,600 (-1,024) |
| set | stable | 100 | try-extend-existing-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | try-extend-new-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 28,672 (2,048) |
| set | stable | 100 | try-fold-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | try-next-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | try-next-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | union-half-overlap | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 34,048 → 45,056 (11,008) |
| set | stable | 100 | union-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 34,560 → 45,056 (10,496) |
| set | stable | 10,000 | all-false-first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | all-true-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | any-first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | any-miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | clear-full-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 20,480 (-467,968) |
| set | stable | 10,000 | clear-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 486,400 (-2,048) |
| set | stable | 10,000 | clear-zero | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | contains-hit-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | contains-miss-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | copied-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 488,448 → 1,168,128 (679,680) |
| set | stable | 10,000 | copy-into-full-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 488,960 → 1,168,128 (679,168) |
| set | stable | 10,000 | difference-half-overlap | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,167,616 → 1,507,328 (339,712) |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,168,128 → 1,507,328 (339,200) |
| set | stable | 10,000 | extend-existing-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | extend-new-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 490,496 (2,048) |
| set | stable | 10,000 | find-first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | find-last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | find-miss | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | first | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | fold-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | for-each-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | from-iter-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 2,162,688 (1,048,576) | 488,448 → 1,168,128 (679,680) |
| set | stable | 10,000 | get-hit-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | get-miss-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | insert-existing-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | insert-new-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 490,496 (2,048) |
| set | stable | 10,000 | insert-new-one | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | intersection-half-overlap | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,167,616 → 1,507,328 (339,712) |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 2,162,688 → 2,162,688 (0) | 1,168,128 → 1,507,328 (339,200) |
| set | stable | 10,000 | is-empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-reverse-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | last | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | len | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | new-empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,960 (512) |
| set | stable | 10,000 | pop-first-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 486,400 (-2,048) |
| set | stable | 10,000 | pop-last-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 487,424 (-1,024) |
| set | stable | 10,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 20,224 → 488,448 (468,224) |
| set | stable | 10,000 | range-empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | range-middle-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | range-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | read-page-middle-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | read-page-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | read-page-zero | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | remove-miss-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | remove-present-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 486,400 (-2,048) |
| set | stable | 10,000 | retain-even-full-bounded | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 304,128 (-184,320) |
| set | stable | 10,000 | take-miss-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | take-present-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 486,400 (-2,048) |
| set | stable | 10,000 | try-extend-existing-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | try-extend-new-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 490,496 (2,048) |
| set | stable | 10,000 | try-fold-full | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | try-next-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | union-half-overlap | 17,891,328 → 17,891,328 (0) | 2,162,688 → 3,211,264 (1,048,576) | 1,167,616 → 2,188,288 (1,020,672) |
| set | stable | 10,000 | union-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 2,162,688 → 3,211,264 (1,048,576) | 1,168,128 → 2,188,288 (1,020,160) |
| set | stable | 100,000 | all-false-first | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | all-true-full | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | any-first | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | any-miss | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | clear-full-bounded | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 20,480 (-4,747,264) |
| set | stable | 100,000 | clear-prefix-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | clear-zero | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | contains-hit-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | contains-miss-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | copied-full | 17,891,328 → 17,891,328 (0) | 5,373,952 → 12,779,520 (7,405,568) | 4,767,744 → 11,565,824 (6,798,080) |
| set | stable | 100,000 | copy-into-full-bounded | 17,891,328 → 17,891,328 (0) | 5,373,952 → 12,779,520 (7,405,568) | 4,768,256 → 11,565,824 (6,797,568) |
| set | stable | 100,000 | difference-half-overlap | 17,891,328 → 17,891,328 (0) | 12,779,520 → 15,990,784 (3,211,264) | 11,565,312 → 14,963,712 (3,398,400) |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 12,779,520 → 15,990,784 (3,211,264) | 11,565,824 → 14,963,712 (3,397,888) |
| set | stable | 100,000 | extend-existing-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | extend-new-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | stable | 100,000 | find-first | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | find-last | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | find-miss | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | first | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | fold-full | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | for-each-full | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | from-iter-full | 17,891,328 → 17,891,328 (0) | 5,373,952 → 12,779,520 (7,405,568) | 4,767,744 → 11,565,824 (6,798,080) |
| set | stable | 100,000 | get-hit-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | get-miss-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | insert-existing-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | insert-new-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | stable | 100,000 | insert-new-one | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | intersection-half-overlap | 17,891,328 → 17,891,328 (0) | 12,779,520 → 15,990,784 (3,211,264) | 11,565,312 → 14,963,712 (3,398,400) |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 12,779,520 → 15,990,784 (3,211,264) | 11,565,824 → 14,963,712 (3,397,888) |
| set | stable | 100,000 | is-empty | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-full | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-prefix-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-reverse-full | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | last | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | len | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | new-empty | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,768,256 (512) |
| set | stable | 100,000 | pop-first-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | pop-last-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 5,373,952 (4,259,840) | 20,224 → 4,767,744 (4,747,520) |
| set | stable | 100,000 | range-empty | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | range-middle-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | range-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | read-page-middle-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | read-page-reverse-middle-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | read-page-zero | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | remove-miss-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | remove-present-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | retain-even-full-bounded | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 2,883,584 (-1,884,160) |
| set | stable | 100,000 | take-miss-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | take-present-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | try-extend-existing-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | try-extend-new-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | stable | 100,000 | try-fold-full | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | try-next-prefix-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 17,891,328 → 17,891,328 (0) | 5,373,952 → 5,373,952 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | union-half-overlap | 17,891,328 → 17,891,328 (0) | 12,779,520 → 22,347,776 (9,568,256) | 11,565,312 → 21,763,072 (10,197,760) |
| set | stable | 100,000 | union-half-overlap-bounded | 17,891,328 → 17,891,328 (0) | 12,779,520 → 22,347,776 (9,568,256) | 11,565,824 → 21,763,072 (10,197,248) |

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
- Input JSON SHA-256: `820b56a4fd8623569051edfa947f06322434c2d2695ac9b4338cfa63dc3953ab`; generator SHA-256: `a8358ec442cc0afec0ef60f6ded430483898620cda3d202ea96ea9000401b0f4`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,044,494 | `ed387c9ef15a769d12eeb137e0f15b9c187bf74ef4f7fde18bbd1269afa26528` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,044,539 | `26849e7fae16c9a1b788cd509031db1a5d666190bd437f5be5166fc82ff261a4` |
| [blob-retained](artifacts/blob-retained.wasm) | 996,545 | `28e8a35d50fe917106d8155ec82904dc28c013ccd19840c6af22b2db33a96c66` |
| [blob-stable](artifacts/blob-stable.wasm) | 996,569 | `d809b5bf20fedd360903cfa163f9457530523b731bd640503e362798d4b864d8` |
| [cell-retained](artifacts/cell-retained.wasm) | 995,876 | `ced55656998b62e458a05e24514994559adeaad864f3d144081d67a4b9e3ebaa` |
| [cell-stable](artifacts/cell-stable.wasm) | 995,921 | `ece6ec2bf1976d7dbb81f0ef58c7cd1c6f0cf54fbf7ffb755f39ece172764f3a` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,044,283 | `452c12c5da215a095bbeb607ccd8c5fc5f913c63e4a7525e25119226998e1346` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,044,328 | `d15824a869542c397fc8984157f0dc72703ca92efb006540d3fe77a8bd42db44` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,040,808 | `202dde1f096fdd65ff074492d9ce009b036017465c0c05eab57bc7c8a5f1613b` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,040,853 | `757ef3114a8297dbbb6e0c8829ef184514cfd0fc681fe7029811695a3ee969cd` |
| [map-retained](artifacts/map-retained.wasm) | 1,219,313 | `4dadf5eed491bafdf4350d79bd2689cb4e6b751b02851b2217848d2d02709ba4` |
| [map-stable](artifacts/map-stable.wasm) | 1,218,375 | `e4d1aa6afea012772f480c04586b9e9ae4a01b127da381b1b7eac31ea49a7f51` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,070,237 | `816910fefae8093b85534d5198cca4c8f0eab657c6e1f8e6c03b82e77327d163` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,070,292 | `05310c43061b09b21a9432cb2680b903f207b56f2d02a891d7d0d4b1fba6aaf5` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,013,537 | `8f97c80d60c363358b9c82d519e1ad752139e05000331429f1f9de41659e9616` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,013,561 | `004b964dfd40e54b7982a9aab7e29f1a922a1560b5ab99b60f076c1d3870da6d` |
| [set-retained](artifacts/set-retained.wasm) | 1,145,490 | `c76d6cae1960638cf83d1c5cf6eee84f7f0a8f3a07536d70f5e0832ab304e9eb` |
| [set-stable](artifacts/set-stable.wasm) | 1,145,562 | `cfa2a6867a645d292e2d7d09f580cfe128ac4be8b8f58dcacef9a3c5f0ff139a` |
