# cdk-rsx collection API benchmark — 2026-10-16 21:49:59 UTC

Focused configuration (complete for the selected cases): 668 cases, 668 verified samples, 670 measured canister messages; 1 trial(s) per case. Sizes: 100. Placements: retained, stable.

Raw verified outputs and per-message snapshots: [api.json](api.json). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

## Measurement boundaries

performance_counter(0). Body includes root scope admission/finalization; inner includes module field access, collection operation, output allocation/checksum. Candid decoding/encoding, request construction, snapshot control, preparation, verification and memory queries excluded. Read workloads execute as updates with immutable scoped access.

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
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 198,227 | 100,768 | 1,982.27 | 1,007.68 |
| cell | retained | 100 | get | 100 / byte | 1 | 111,417 | 17,899 | 1,114.17 | 178.99 |
| cell | retained | 100 | populate | 1 / set | 1 | 200,921 | 103,762 | 200,921 | 103,762 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 221,498 | 124,049 | 221,498 | 124,049 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 198,554 | 101,105 | 198,554 | 101,105 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 198,993 | 101,534 | 198,993 | 101,534 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 217,837 | 120,388 | 217,837 | 120,388 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 194,768 | 97,332 | 194,768 | 97,332 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 195,398 | 97,939 | 195,398 | 97,939 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 361,770 | 263,622 | 3,617.70 | 2,636.22 |
| cell | stable | 100 | get | 100 / byte | 1 | 195,025 | 100,818 | 1,950.25 | 1,008.18 |
| cell | stable | 100 | populate | 1 / set | 1 | 364,582 | 266,734 | 364,582 | 266,734 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 386,296 | 288,392 | 386,296 | 288,392 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 362,045 | 263,941 | 362,045 | 263,941 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 363,426 | 265,392 | 363,426 | 265,392 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 381,086 | 283,062 | 381,086 | 283,062 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 356,764 | 258,753 | 356,764 | 258,753 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 357,355 | 259,321 | 357,355 | 259,321 |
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
| cell | retained | 100 | edit_each_byte | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | get | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | populate | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,200 → 19,456 (256) |
| cell | retained | 100 | replace_grow | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,712 (256) |
| cell | retained | 100 | replace_same_size | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_empty | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,200 (-256) |
| cell | retained | 100 | set_grow | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,712 (256) |
| cell | retained | 100 | set_same_size | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_shrink | 17,891,328 → 17,891,328 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | edit_each_byte | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | get | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | populate | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,200 → 19,456 (256) |
| cell | stable | 100 | replace_grow | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,712 (256) |
| cell | stable | 100 | replace_same_size | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_empty | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,200 (-256) |
| cell | stable | 100 | set_grow | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,712 (256) |
| cell | stable | 100 | set_same_size | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_shrink | 17,891,328 → 17,891,328 (0) | 1,114,112 → 1,114,112 (0) | 19,456 → 19,456 (0) |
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
- Input JSON SHA-256: `320b1c28a8dcf8dccab49197187826e917959dc2518892ea967d97973843cb78`; generator SHA-256: `a8358ec442cc0afec0ef60f6ded430483898620cda3d202ea96ea9000401b0f4`.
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
