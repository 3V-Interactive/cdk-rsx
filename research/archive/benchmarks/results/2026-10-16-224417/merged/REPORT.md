# cdk-rsx collection API benchmark — 2026-10-16 22:50:06 UTC

Full default matrix: 2,004 cases, 6,012 verified samples, 22,050 measured canister messages; 3 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 672,180 | 416,638 | 21,005.62 | 13,019.94 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 430,514 | 174,941 | 430,514 | 174,941 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 264,443 | 12,145 | 264,443 | 12,145 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 342,332 | 90,034 | 10,697.88 | 2,813.56 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 266,411 | 14,113 | 266,411 | 14,113 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 264,671 | 12,373 | 264,671 | 12,373 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 264,325 | 12,027 | 264,325 | 12,027 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 292,268 | 39,970 | 5,730.75 | 783.73 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 317,148 | 64,850 | 3,171.48 | 648.50 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 292,261 | 39,963 | 5,730.61 | 783.59 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 317,141 | 64,843 | 3,171.41 | 648.43 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 292,290 | 39,992 | 5,731.18 | 784.16 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 317,170 | 64,872 | 3,171.70 | 648.72 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 265,235 | 12,937 | 265,235 | 12,937 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 281,863 | 29,565 | 8,808.22 | 923.91 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 315,481 | 63,183 | 3,154.81 | 631.83 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 281,326 | 29,028 | 8,791.44 | 907.12 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 271,385 | 19,087 | 8,480.78 | 596.47 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 266,151 | 13,853 | 266,151 | 13,853 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 265,866 | 13,568 | 265,866 | 13,568 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 315,135 | 62,837 | 3,151.35 | 628.37 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 281,282 | 28,984 | 8,790.06 | 905.75 |
| append-log | retained | 100 | len | 1 / call | 1 | 264,334 | 12,036 | 264,334 | 12,036 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 264,443 | 12,145 | 264,443 | 12,145 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 1,043,817 | 788,385 | 10,438.17 | 7,883.85 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 552,854 | 297,281 | 5,528.54 | 2,972.81 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 519,875 | 264,302 | 16,246.09 | 8,259.44 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 266,350 | 10,777 | 266,350 | 10,777 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 429,689 | 174,116 | 429,689 | 174,116 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 264,044 | 11,746 | 264,044 | 11,746 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 271,038 | 18,740 | 8,469.94 | 585.62 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 267,601 | 15,303 | 33,450.12 | 1,912.88 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 832,743 | 577,315 | 26,023.22 | 18,041.09 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 680,528 | 424,955 | 680,528 | 424,955 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 264,443 | 12,145 | 264,443 | 12,145 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 438,506 | 186,326 | 13,703.31 | 5,822.69 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 266,773 | 14,475 | 266,773 | 14,475 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 264,671 | 12,373 | 264,671 | 12,373 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 264,445 | 12,147 | 264,445 | 12,147 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,826,690 | 2,574,392 | 565.22 | 514.78 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,466,410 | 5,214,112 | 546.64 | 521.41 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,826,683 | 2,574,385 | 565.22 | 514.77 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,466,403 | 5,214,105 | 546.64 | 521.41 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,826,947 | 2,574,666 | 565.28 | 514.83 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,466,667 | 5,214,386 | 546.67 | 521.44 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 265,235 | 12,937 | 265,235 | 12,937 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 282,225 | 29,927 | 8,819.53 | 935.22 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,375,643 | 5,123,345 | 537.56 | 512.33 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 281,326 | 29,028 | 8,791.44 | 907.12 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 271,660 | 19,362 | 8,489.38 | 605.06 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 266,513 | 14,215 | 266,513 | 14,215 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 266,228 | 13,930 | 266,228 | 13,930 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,266,397 | 5,014,099 | 526.64 | 501.41 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 281,644 | 29,346 | 8,801.38 | 917.06 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 264,454 | 12,156 | 264,454 | 12,156 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 264,443 | 12,145 | 264,443 | 12,145 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 62,507,496 | 57,398,790 | 6,250.75 | 5,739.88 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 611,035 | 355,462 | 2,386.86 | 1,388.52 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 522,856 | 267,283 | 16,339.25 | 8,352.59 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 266,350 | 10,777 | 266,350 | 10,777 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 429,689 | 174,116 | 429,689 | 174,116 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 264,044 | 11,746 | 264,044 | 11,746 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 271,313 | 19,015 | 8,478.53 | 594.22 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 347,601 | 95,303 | 43,450.12 | 11,912.88 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 993,143 | 737,715 | 31,035.72 | 23,053.59 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 590,514 | 334,941 | 590,514 | 334,941 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 264,443 | 12,145 | 264,443 | 12,145 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,489,366 | 1,237,186 | 46,542.69 | 38,662.06 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 427,135 | 174,837 | 427,135 | 174,837 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 264,671 | 12,373 | 264,671 | 12,373 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 264,445 | 12,147 | 264,445 | 12,147 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,429,816 | 26,177,518 | 528.59 | 523.54 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,592,244 | 52,339,946 | 525.92 | 523.40 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,429,809 | 26,177,511 | 528.59 | 523.54 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,592,237 | 52,339,939 | 525.92 | 523.40 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,430,073 | 26,177,792 | 528.59 | 523.55 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,592,501 | 52,340,220 | 525.93 | 523.40 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 265,235 | 12,937 | 265,235 | 12,937 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 442,587 | 190,289 | 13,830.84 | 5,946.53 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,691,477 | 51,439,179 | 516.91 | 514.39 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 281,326 | 29,028 | 8,791.44 | 907.12 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 431,581 | 179,283 | 13,486.91 | 5,602.59 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 426,875 | 174,577 | 426,875 | 174,577 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 426,590 | 174,292 | 426,590 | 174,292 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,592,231 | 50,339,933 | 505.92 | 503.40 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 442,006 | 189,708 | 13,812.69 | 5,928.38 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 264,454 | 12,156 | 264,454 | 12,156 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 264,443 | 12,145 | 264,443 | 12,145 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 669,777,939 | 619,712,683 | 6,697.78 | 6,197.13 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 694,411 | 438,838 | 2,712.54 | 1,714.21 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 603,278 | 347,705 | 18,852.44 | 10,865.78 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 266,350 | 10,777 | 266,350 | 10,777 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 429,689 | 174,116 | 429,689 | 174,116 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 264,044 | 11,746 | 264,044 | 11,746 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 431,234 | 178,936 | 13,476.06 | 5,591.75 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 347,601 | 95,303 | 43,450.12 | 11,912.88 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 823,464 | 567,593 | 25,733.25 | 17,737.28 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 511,294 | 255,392 | 511,294 | 255,392 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 345,497 | 92,870 | 345,497 | 92,870 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 422,182 | 169,555 | 13,193.19 | 5,298.59 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 347,393 | 94,766 | 347,393 | 94,766 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 345,725 | 93,098 | 345,725 | 93,098 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 345,379 | 92,752 | 345,379 | 92,752 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 378,362 | 125,735 | 7,418.86 | 2,465.39 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 408,250 | 155,623 | 4,082.50 | 1,556.23 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 378,355 | 125,728 | 7,418.73 | 2,465.25 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 408,243 | 155,616 | 4,082.43 | 1,556.16 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 378,384 | 125,757 | 7,419.29 | 2,465.82 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 408,272 | 155,645 | 4,082.72 | 1,556.45 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 346,201 | 93,574 | 346,201 | 93,574 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 365,981 | 113,354 | 11,436.91 | 3,542.31 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 406,583 | 153,956 | 4,065.83 | 1,539.56 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 365,532 | 112,905 | 11,422.88 | 3,528.28 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 353,998 | 101,263 | 11,062.44 | 3,164.47 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 347,029 | 94,402 | 347,029 | 94,402 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 346,864 | 94,228 | 346,864 | 94,228 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 406,237 | 153,610 | 4,062.37 | 1,536.10 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 365,400 | 112,773 | 11,418.75 | 3,524.16 |
| append-log | stable | 100 | len | 1 / call | 1 | 345,388 | 92,761 | 345,388 | 92,761 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 345,497 | 92,870 | 345,497 | 92,870 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 1,250,113 | 994,352 | 12,501.13 | 9,943.52 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 709,648 | 453,746 | 7,096.48 | 4,537.46 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 679,820 | 423,918 | 21,244.38 | 13,247.44 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 347,404 | 91,502 | 347,404 | 91,502 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 510,562 | 254,660 | 510,562 | 254,660 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 345,098 | 92,471 | 345,098 | 92,471 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 353,651 | 100,916 | 11,051.59 | 3,153.62 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 350,157 | 97,416 | 43,769.62 | 12,177 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 983,928 | 728,171 | 30,747.75 | 22,755.34 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 840,207 | 584,305 | 840,207 | 584,305 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 345,497 | 92,870 | 345,497 | 92,870 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 594,792 | 342,283 | 18,587.25 | 10,696.34 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 347,667 | 95,040 | 347,667 | 95,040 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 345,725 | 93,098 | 345,725 | 93,098 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 345,499 | 92,872 | 345,499 | 92,872 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,494,032 | 3,241,405 | 698.67 | 648.15 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,639,920 | 6,387,293 | 663.99 | 638.73 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,494,025 | 3,241,398 | 698.67 | 648.15 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,639,913 | 6,387,286 | 663.99 | 638.73 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,494,289 | 3,241,679 | 698.72 | 648.21 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,640,177 | 6,387,567 | 664.02 | 638.76 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 346,201 | 93,574 | 346,201 | 93,574 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 446,255 | 193,628 | 13,945.47 | 6,050.88 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,549,153 | 6,296,526 | 654.92 | 629.65 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 365,532 | 112,905 | 11,422.88 | 3,528.28 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 435,803 | 183,062 | 13,618.84 | 5,720.69 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 347,303 | 94,676 | 347,303 | 94,676 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 347,138 | 94,502 | 347,138 | 94,502 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,439,907 | 6,187,280 | 643.99 | 618.73 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 445,674 | 193,047 | 13,927.31 | 6,032.72 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 345,508 | 92,881 | 345,508 | 92,881 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 345,497 | 92,870 | 345,497 | 92,870 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 66,190,913 | 61,075,627 | 6,619.09 | 6,107.56 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 762,752 | 506,850 | 2,979.50 | 1,979.88 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 682,301 | 426,399 | 21,321.91 | 13,324.97 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 347,404 | 91,502 | 347,404 | 91,502 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 510,562 | 254,660 | 510,562 | 254,660 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 345,098 | 92,471 | 345,098 | 92,471 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 435,456 | 182,715 | 13,608 | 5,709.84 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 350,043 | 97,416 | 43,755.38 | 12,177 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 984,240 | 728,483 | 30,757.50 | 22,765.09 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 671,294 | 415,392 | 671,294 | 415,392 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 345,497 | 92,870 | 345,497 | 92,870 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,083,012 | 830,503 | 33,844.12 | 25,953.22 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 427,941 | 175,314 | 427,941 | 175,314 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 345,725 | 93,098 | 345,725 | 93,098 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 345,499 | 92,872 | 345,499 | 92,872 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,653,342 | 31,400,715 | 633.05 | 628.00 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,878,210 | 62,625,583 | 628.78 | 626.26 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,653,335 | 31,400,708 | 633.05 | 628.00 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,878,203 | 62,625,576 | 628.78 | 626.26 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,653,599 | 31,400,989 | 633.06 | 628.01 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,878,467 | 62,625,857 | 628.78 | 626.26 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 346,201 | 93,574 | 346,201 | 93,574 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 526,529 | 273,902 | 16,454.03 | 8,559.44 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,977,443 | 61,724,816 | 619.77 | 617.25 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 365,532 | 112,905 | 11,422.88 | 3,528.28 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 514,169 | 261,428 | 16,067.78 | 8,169.62 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 427,577 | 174,950 | 427,577 | 174,950 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 427,412 | 174,776 | 427,412 | 174,776 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,878,197 | 60,625,570 | 608.78 | 606.26 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 525,948 | 273,321 | 16,435.88 | 8,541.28 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 345,508 | 92,881 | 345,508 | 92,881 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 345,497 | 92,870 | 345,497 | 92,870 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 688,487,274 | 638,357,534 | 6,884.87 | 6,383.58 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 845,424 | 589,522 | 3,302.44 | 2,302.82 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 762,635 | 506,733 | 23,832.34 | 15,835.41 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 347,404 | 91,502 | 347,404 | 91,502 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 510,562 | 254,660 | 510,562 | 254,660 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 345,098 | 92,471 | 345,098 | 92,471 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 513,822 | 261,081 | 16,056.94 | 8,158.78 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 350,043 | 97,416 | 43,755.38 | 12,177 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 354,589 | 99,513 | 354,589 | 99,513 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 564,700 | 309,359 | 35.29 | 19.33 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 264,632 | 9,556 | 264,632 | 9,556 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 264,129 | 11,906 | 264,129 | 11,906 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 290,748 | 38,525 | 2,907.48 | 385.25 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 278,844 | 26,621 | 2,788.44 | 266.21 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 274,840 | 22,617 | 4,294.38 | 353.39 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 265,682 | 13,459 | 265,682 | 13,459 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 275,568 | 23,345 | 5,511.36 | 466.90 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 264,500 | 12,277 | 264,500 | 12,277 |
| blob | retained | 100 | finish | 1 / call | 1 | 346,056 | 90,980 | 346,056 | 90,980 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 264,616 | 9,530 | 264,616 | 9,530 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 264,404 | 12,181 | 264,404 | 12,181 |
| blob | retained | 100 | len | 1 / call | 1 | 264,412 | 12,189 | 264,412 | 12,189 |
| blob | retained | 100 | populate | 100 / byte | 1 | 553,650 | 298,464 | 5,536.50 | 2,984.64 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 274,351 | 22,128 | 17,146.94 | 1,383 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 264,811 | 12,588 | 264,811 | 12,588 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 274,791 | 22,568 | 4,293.61 | 352.62 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 275,247 | 23,024 | 2,752.47 | 230.24 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 274,729 | 22,506 | 5,494.58 | 450.12 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 265,480 | 13,257 | 265,480 | 13,257 |
| blob | retained | 100 | stats | 1 / call | 1 | 264,337 | 12,114 | 264,337 | 12,114 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 355,068 | 99,744 | 355,068 | 99,744 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 564,683 | 309,359 | 35.29 | 19.33 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 265,111 | 9,787 | 265,111 | 9,787 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 264,377 | 12,148 | 264,377 | 12,148 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 389,702 | 137,479 | 38.97 | 13.75 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 389,104 | 136,881 | 38.91 | 13.69 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 274,840 | 22,617 | 4,294.38 | 353.39 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 265,682 | 13,459 | 265,682 | 13,459 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 276,329 | 24,106 | 2,158.82 | 188.33 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 264,500 | 12,277 | 264,500 | 12,277 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 346,535 | 91,211 | 346,535 | 91,211 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 264,605 | 9,519 | 264,605 | 9,519 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 264,404 | 12,181 | 264,404 | 12,181 |
| blob | retained | 10,000 | len | 1 / call | 1 | 264,412 | 12,189 | 264,412 | 12,189 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 563,684 | 308,233 | 56.37 | 30.82 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 274,351 | 22,128 | 17,146.94 | 1,383 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 264,811 | 12,588 | 264,811 | 12,588 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 274,791 | 22,568 | 4,293.61 | 352.62 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 388,869 | 136,528 | 38.89 | 13.65 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 275,527 | 23,304 | 2,152.55 | 182.06 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 265,471 | 13,248 | 265,471 | 13,248 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 264,337 | 12,114 | 264,337 | 12,114 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 515,104 | 259,764 | 515,104 | 259,764 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 884,719 | 629,379 | 55.29 | 39.34 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 265,137 | 9,797 | 265,137 | 9,797 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 264,848 | 12,390 | 264,848 | 12,390 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,437,457 | 1,184,980 | 14.37 | 11.85 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,594,225 | 1,341,748 | 15.94 | 13.42 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 275,580 | 23,103 | 4,305.94 | 360.98 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 266,416 | 13,939 | 266,416 | 13,939 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 356,858 | 104,381 | 2,787.95 | 815.48 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 265,229 | 12,752 | 265,229 | 12,752 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 346,561 | 91,221 | 346,561 | 91,221 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 265,092 | 9,751 | 265,092 | 9,751 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 265,120 | 12,643 | 265,120 | 12,643 |
| blob | retained | 100,000 | len | 1 / call | 1 | 265,128 | 12,651 | 265,128 | 12,651 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 4,876,961 | 3,088,842 | 48.77 | 30.89 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 284,270 | 31,793 | 2,220.86 | 248.38 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 265,541 | 13,064 | 265,541 | 13,064 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 275,531 | 23,054 | 4,305.17 | 360.22 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,885,568 | 1,633,091 | 18.86 | 16.33 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 356,281 | 103,804 | 2,783.45 | 810.97 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 266,222 | 13,745 | 266,222 | 13,745 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 265,053 | 12,576 | 265,053 | 12,576 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 675,295 | 419,776 | 675,295 | 419,776 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 964,059 | 708,389 | 60.25 | 44.27 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 345,911 | 90,392 | 345,911 | 90,392 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 345,408 | 92,742 | 345,408 | 92,742 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 531,243 | 278,691 | 5,312.43 | 2,786.91 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 519,339 | 266,787 | 5,193.39 | 2,667.87 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 515,335 | 262,783 | 8,052.11 | 4,105.98 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 346,736 | 94,184 | 346,736 | 94,184 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 516,063 | 263,511 | 10,321.26 | 5,270.22 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 345,554 | 93,002 | 345,554 | 93,002 |
| blob | stable | 100 | finish | 1 / call | 1 | 427,335 | 171,816 | 427,335 | 171,816 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 345,670 | 90,255 | 345,670 | 90,255 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 345,458 | 92,906 | 345,458 | 92,906 |
| blob | stable | 100 | len | 1 / call | 1 | 345,466 | 92,914 | 345,466 | 92,914 |
| blob | stable | 100 | populate | 100 / byte | 1 | 947,603 | 691,846 | 9,476.03 | 6,918.46 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 514,846 | 262,294 | 32,177.88 | 16,393.38 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 345,865 | 93,313 | 345,865 | 93,313 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 515,286 | 262,734 | 8,051.34 | 4,105.22 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 515,742 | 263,190 | 5,157.42 | 2,631.90 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 515,224 | 262,672 | 10,304.48 | 5,253.44 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 346,534 | 93,982 | 346,534 | 93,982 |
| blob | stable | 100 | stats | 1 / call | 1 | 345,391 | 92,839 | 345,391 | 92,839 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 675,549 | 419,896 | 675,549 | 419,896 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 964,042 | 708,389 | 60.25 | 44.27 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 346,165 | 90,512 | 346,165 | 90,512 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 345,431 | 92,873 | 345,431 | 92,873 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 630,197 | 377,645 | 63.02 | 37.76 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 629,113 | 376,561 | 62.91 | 37.66 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 515,335 | 262,783 | 8,052.11 | 4,105.98 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 346,736 | 94,184 | 346,736 | 94,184 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 436,824 | 184,272 | 3,412.69 | 1,439.62 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 345,554 | 93,002 | 345,554 | 93,002 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 427,589 | 171,936 | 427,589 | 171,936 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 345,659 | 90,244 | 345,659 | 90,244 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 345,458 | 92,906 | 345,458 | 92,906 |
| blob | stable | 10,000 | len | 1 / call | 1 | 345,466 | 92,914 | 345,466 | 92,914 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 957,623 | 701,729 | 95.76 | 70.17 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 434,846 | 182,294 | 27,177.88 | 11,393.38 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 345,865 | 93,313 | 345,865 | 93,313 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 515,286 | 262,734 | 8,051.34 | 4,105.22 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 629,364 | 376,694 | 62.94 | 37.67 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 436,022 | 183,470 | 3,406.42 | 1,433.36 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 346,525 | 93,973 | 346,525 | 93,973 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 345,391 | 92,839 | 345,391 | 92,839 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 675,585 | 419,916 | 675,585 | 419,916 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 1,127,134 | 871,465 | 70.45 | 54.47 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 346,191 | 90,522 | 346,191 | 90,522 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 345,902 | 93,115 | 345,902 | 93,115 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,675,546 | 1,422,740 | 16.76 | 14.23 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,826,482 | 1,573,676 | 18.26 | 15.74 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 516,075 | 263,269 | 8,063.67 | 4,113.58 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 347,470 | 94,664 | 347,470 | 94,664 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 517,353 | 264,547 | 4,041.82 | 2,066.77 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 346,279 | 93,464 | 346,279 | 93,464 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 427,615 | 171,946 | 427,615 | 171,946 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 346,142 | 90,463 | 346,142 | 90,463 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 346,170 | 93,355 | 346,170 | 93,355 |
| blob | stable | 100,000 | len | 1 / call | 1 | 346,178 | 93,363 | 346,178 | 93,363 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 7,015,776 | 5,225,007 | 70.16 | 52.25 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 524,364 | 271,558 | 4,096.59 | 2,121.55 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 346,595 | 93,789 | 346,595 | 93,789 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 516,026 | 263,220 | 8,062.91 | 4,112.81 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 2,123,657 | 1,870,851 | 21.24 | 18.71 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 516,776 | 263,970 | 4,037.31 | 2,062.27 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 347,272 | 94,457 | 347,272 | 94,457 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 346,103 | 93,288 | 346,103 | 93,288 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 435,482 | 179,998 | 4,354.82 | 1,799.98 |
| cell | retained | 100 | get | 100 / byte | 1 | 269,434 | 17,129 | 2,694.34 | 171.29 |
| cell | retained | 100 | populate | 1 / set | 1 | 517,697 | 262,513 | 517,697 | 262,513 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 536,232 | 280,758 | 536,232 | 280,758 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 435,809 | 180,335 | 435,809 | 180,335 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 515,348 | 259,864 | 515,348 | 259,864 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 532,571 | 277,097 | 532,571 | 277,097 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 432,023 | 176,562 | 432,023 | 176,562 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 432,653 | 177,169 | 432,653 | 177,169 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 485,794 | 230,310 | 48.58 | 23.03 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 368,068 | 115,763 | 36.81 | 11.58 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 464,743 | 209,559 | 464,743 | 209,559 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 484,992 | 229,243 | 484,992 | 229,243 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 484,068 | 228,319 | 484,068 | 228,319 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 435,348 | 179,864 | 435,348 | 179,864 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 382,338 | 126,589 | 382,338 | 126,589 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 381,414 | 125,665 | 381,414 | 125,665 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 367,146 | 111,397 | 367,146 | 111,397 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,638,294 | 2,382,810 | 26.38 | 23.83 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,668,068 | 1,415,763 | 16.68 | 14.16 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,473,973 | 1,218,789 | 1,473,973 | 1,218,789 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,934,992 | 2,679,243 | 2,934,992 | 2,679,243 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,934,068 | 2,678,319 | 2,934,068 | 2,678,319 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 595,348 | 339,864 | 595,348 | 339,864 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,612,338 | 1,356,589 | 1,612,338 | 1,356,589 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,611,414 | 1,355,665 | 1,611,414 | 1,355,665 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 1,142,146 | 886,397 | 1,142,146 | 886,397 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 597,725 | 341,811 | 5,977.25 | 3,418.11 |
| cell | stable | 100 | get | 100 / byte | 1 | 431,995 | 179,260 | 4,319.95 | 1,792.60 |
| cell | stable | 100 | populate | 1 / set | 1 | 759,530 | 503,903 | 759,530 | 503,903 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 778,846 | 523,049 | 778,846 | 523,049 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 598,281 | 342,364 | 598,281 | 342,364 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 757,899 | 502,086 | 757,899 | 502,086 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 773,528 | 517,725 | 773,528 | 517,725 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 592,826 | 337,036 | 592,826 | 337,036 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 593,456 | 337,643 | 593,456 | 337,643 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 827,891 | 571,950 | 82.79 | 57.20 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 630,258 | 377,496 | 63.03 | 37.75 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 864,550 | 608,923 | 864,550 | 608,923 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 987,045 | 730,999 | 987,045 | 730,999 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 986,121 | 730,075 | 986,121 | 730,075 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 835,679 | 579,866 | 835,679 | 579,866 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 703,366 | 447,174 | 703,366 | 447,174 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 702,442 | 446,250 | 702,442 | 446,250 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 688,174 | 431,982 | 688,174 | 431,982 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 3,320,391 | 3,064,450 | 33.20 | 30.64 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,350,258 | 2,097,496 | 23.50 | 20.97 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,711,788 | 1,456,161 | 1,711,788 | 1,456,161 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,457,045 | 3,200,999 | 3,457,045 | 3,200,999 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,456,121 | 3,200,075 | 3,456,121 | 3,200,075 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 835,679 | 579,866 | 835,679 | 579,866 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,773,366 | 1,517,174 | 1,773,366 | 1,517,174 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,772,442 | 1,516,250 | 1,772,442 | 1,516,250 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 1,303,174 | 1,046,982 | 1,303,174 | 1,046,982 |
| deque | retained | 100 | back | 1 / entry | 1 | 265,771 | 13,473 | 265,771 | 13,473 |
| deque | retained | 100 | front | 1 / entry | 1 | 265,745 | 13,447 | 265,745 | 13,447 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 341,382 | 89,084 | 10,668.19 | 2,783.88 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 266,391 | 14,093 | 266,391 | 14,093 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 264,634 | 12,336 | 264,634 | 12,336 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 264,300 | 12,002 | 264,300 | 12,002 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 292,386 | 40,088 | 5,733.06 | 786.04 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 317,315 | 65,017 | 3,173.15 | 650.17 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 292,379 | 40,081 | 5,732.92 | 785.90 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 317,308 | 65,010 | 3,173.08 | 650.10 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 292,408 | 40,110 | 5,733.49 | 786.47 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 317,337 | 65,039 | 3,173.37 | 650.39 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 265,304 | 13,006 | 265,304 | 13,006 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 281,964 | 29,666 | 8,811.38 | 927.06 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 315,680 | 63,382 | 3,156.80 | 633.82 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 281,457 | 29,159 | 8,795.53 | 911.22 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 271,436 | 19,138 | 8,482.38 | 598.06 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 266,197 | 13,899 | 266,197 | 13,899 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 265,912 | 13,614 | 265,912 | 13,614 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 315,302 | 63,004 | 3,153.02 | 630.04 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 281,365 | 29,067 | 8,792.66 | 908.34 |
| deque | retained | 100 | len | 1 / call | 1 | 264,307 | 12,009 | 264,307 | 12,009 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 656,173 | 400,647 | 20,505.41 | 12,520.22 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 429,809 | 174,283 | 429,809 | 174,283 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 656,857 | 401,331 | 20,526.78 | 12,541.59 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 429,959 | 174,433 | 429,959 | 174,433 |
| deque | retained | 100 | populate | 100 / entry | 1 | 1,023,240 | 767,988 | 10,232.40 | 7,679.88 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 664,919 | 409,424 | 20,778.72 | 12,794.50 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 429,670 | 174,144 | 429,670 | 174,144 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 665,315 | 409,820 | 20,791.09 | 12,806.88 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 429,680 | 174,154 | 429,680 | 174,154 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 265,684 | 13,386 | 265,684 | 13,386 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 271,629 | 19,331 | 8,488.41 | 604.09 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 268,193 | 15,895 | 33,524.12 | 1,986.88 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 553,041 | 297,515 | 5,530.41 | 2,975.15 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 519,832 | 264,306 | 16,244.75 | 8,259.56 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 429,516 | 173,990 | 429,516 | 173,990 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 345,891 | 93,593 | 345,891 | 93,593 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 265,865 | 13,567 | 265,865 | 13,567 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 437,556 | 185,376 | 13,673.62 | 5,793 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 266,753 | 14,455 | 266,753 | 14,455 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 264,634 | 12,336 | 264,634 | 12,336 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 264,420 | 12,122 | 264,420 | 12,122 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,831,758 | 2,579,460 | 566.24 | 515.79 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,476,477 | 5,224,179 | 547.65 | 522.42 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,831,751 | 2,579,453 | 566.24 | 515.79 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,476,470 | 5,224,172 | 547.65 | 522.42 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,832,015 | 2,579,734 | 566.29 | 515.84 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,476,734 | 5,224,453 | 547.67 | 522.45 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 265,304 | 13,006 | 265,304 | 13,006 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 282,326 | 30,028 | 8,822.69 | 938.38 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,385,742 | 5,133,444 | 538.57 | 513.34 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 281,457 | 29,159 | 8,795.53 | 911.22 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 271,711 | 19,413 | 8,490.97 | 606.66 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 266,559 | 14,261 | 266,559 | 14,261 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 266,274 | 13,976 | 266,274 | 13,976 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,276,464 | 5,024,166 | 527.65 | 502.42 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 281,727 | 29,429 | 8,803.97 | 919.66 |
| deque | retained | 10,000 | len | 1 / call | 1 | 264,427 | 12,129 | 264,427 | 12,129 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 818,016 | 562,490 | 25,563 | 17,577.81 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 509,929 | 254,403 | 509,929 | 254,403 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 660,049 | 404,523 | 20,626.53 | 12,641.34 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 429,959 | 174,433 | 429,959 | 174,433 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 61,024,085 | 55,916,527 | 6,102.41 | 5,591.65 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 825,415 | 569,889 | 25,794.22 | 17,809.03 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 679,684 | 424,158 | 679,684 | 424,158 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 825,811 | 570,285 | 25,806.59 | 17,821.41 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 429,680 | 174,154 | 429,680 | 174,154 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 265,684 | 13,386 | 265,684 | 13,386 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 271,904 | 19,606 | 8,497 | 612.69 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 348,193 | 95,895 | 43,524.12 | 11,986.88 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 611,902 | 356,376 | 2,390.24 | 1,392.09 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 522,813 | 267,287 | 16,337.91 | 8,352.72 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 429,516 | 173,990 | 429,516 | 173,990 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 345,891 | 93,593 | 345,891 | 93,593 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 265,865 | 13,567 | 265,865 | 13,567 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,488,416 | 1,236,236 | 46,513 | 38,632.38 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 427,115 | 174,817 | 427,115 | 174,817 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 264,634 | 12,336 | 264,634 | 12,336 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 264,420 | 12,122 | 264,420 | 12,122 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,479,884 | 26,227,586 | 529.59 | 524.54 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,692,311 | 52,440,013 | 526.92 | 524.40 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,479,877 | 26,227,579 | 529.59 | 524.54 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,692,304 | 52,440,006 | 526.92 | 524.40 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,480,141 | 26,227,860 | 529.59 | 524.55 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,692,568 | 52,440,287 | 526.93 | 524.40 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 265,304 | 13,006 | 265,304 | 13,006 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 442,688 | 190,390 | 13,834 | 5,949.69 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,791,576 | 51,539,278 | 517.92 | 515.39 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 281,457 | 29,159 | 8,795.53 | 911.22 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 431,633 | 179,335 | 13,488.53 | 5,604.22 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 426,921 | 174,623 | 426,921 | 174,623 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 426,636 | 174,338 | 426,636 | 174,338 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,692,298 | 50,440,000 | 506.92 | 504.40 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 442,089 | 189,791 | 13,815.28 | 5,930.97 |
| deque | retained | 100,000 | len | 1 / call | 1 | 264,427 | 12,129 | 264,427 | 12,129 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 978,438 | 722,912 | 30,576.19 | 22,591 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 509,929 | 254,403 | 509,929 | 254,403 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 740,471 | 484,945 | 23,139.72 | 15,154.53 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 429,959 | 174,433 | 429,959 | 174,433 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 655,000,922 | 604,945,614 | 6,550.01 | 6,049.46 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 985,815 | 730,289 | 30,806.72 | 22,821.53 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 589,670 | 334,144 | 589,670 | 334,144 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 906,211 | 650,685 | 28,319.09 | 20,333.91 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 429,680 | 174,154 | 429,680 | 174,154 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 265,684 | 13,386 | 265,684 | 13,386 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 431,826 | 179,528 | 13,494.56 | 5,610.25 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 348,193 | 95,895 | 43,524.12 | 11,986.88 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 695,278 | 439,752 | 2,715.93 | 1,717.78 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 603,235 | 347,709 | 18,851.09 | 10,865.91 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 429,516 | 173,990 | 429,516 | 173,990 |
| deque | stable | 100 | back | 1 / entry | 1 | 346,841 | 94,214 | 346,841 | 94,214 |
| deque | stable | 100 | front | 1 / entry | 1 | 346,815 | 94,188 | 346,815 | 94,188 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 421,232 | 168,605 | 13,163.50 | 5,268.91 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 347,373 | 94,746 | 347,373 | 94,746 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 345,688 | 93,061 | 345,688 | 93,061 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 345,354 | 92,727 | 345,354 | 92,727 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 378,480 | 125,853 | 7,421.18 | 2,467.71 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 408,417 | 155,790 | 4,084.17 | 1,557.90 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 378,473 | 125,846 | 7,421.04 | 2,467.57 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 408,410 | 155,783 | 4,084.10 | 1,557.83 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 378,502 | 125,875 | 7,421.61 | 2,468.14 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 408,439 | 155,812 | 4,084.39 | 1,558.12 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 346,270 | 93,643 | 346,270 | 93,643 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 366,082 | 113,455 | 11,440.06 | 3,545.47 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 406,782 | 154,155 | 4,067.82 | 1,541.55 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 365,663 | 113,036 | 11,426.97 | 3,532.38 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 354,049 | 101,314 | 11,064.03 | 3,166.06 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 347,075 | 94,448 | 347,075 | 94,448 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 346,910 | 94,274 | 346,910 | 94,274 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 406,404 | 153,777 | 4,064.04 | 1,537.77 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 365,483 | 112,856 | 11,421.34 | 3,526.75 |
| deque | stable | 100 | len | 1 / call | 1 | 345,361 | 92,734 | 345,361 | 92,734 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 813,835 | 557,980 | 25,432.34 | 17,436.88 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 510,786 | 254,931 | 510,786 | 254,931 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 814,519 | 558,664 | 25,453.72 | 17,458.25 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 510,936 | 255,081 | 510,936 | 255,081 |
| deque | stable | 100 | populate | 100 / entry | 1 | 1,229,503 | 973,922 | 12,295.03 | 9,739.22 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 816,192 | 560,368 | 25,506 | 17,511.50 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 510,450 | 254,595 | 510,450 | 254,595 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 816,588 | 560,764 | 25,518.38 | 17,523.88 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 510,460 | 254,605 | 510,460 | 254,605 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 346,650 | 94,023 | 346,650 | 94,023 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 354,242 | 101,507 | 11,070.06 | 3,172.09 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 350,749 | 98,008 | 43,843.62 | 12,251 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 709,835 | 453,980 | 7,098.35 | 4,539.80 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 679,777 | 423,922 | 21,243.03 | 13,247.56 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 510,389 | 254,534 | 510,389 | 254,534 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 346,961 | 94,334 | 346,961 | 94,334 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 346,935 | 94,308 | 346,935 | 94,308 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 593,842 | 341,333 | 18,557.56 | 10,666.66 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 347,647 | 95,020 | 347,647 | 95,020 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 345,688 | 93,061 | 345,688 | 93,061 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 345,474 | 92,847 | 345,474 | 92,847 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,499,100 | 3,246,473 | 699.68 | 649.16 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,649,987 | 6,397,360 | 665.00 | 639.74 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,499,093 | 3,246,466 | 699.68 | 649.16 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,649,980 | 6,397,353 | 665.00 | 639.74 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,499,357 | 3,246,747 | 699.73 | 649.22 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,650,244 | 6,397,634 | 665.02 | 639.76 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 346,270 | 93,643 | 346,270 | 93,643 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 446,356 | 193,729 | 13,948.62 | 6,054.03 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,559,252 | 6,306,625 | 655.93 | 630.66 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 365,663 | 113,036 | 11,426.97 | 3,532.38 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 435,854 | 183,113 | 13,620.44 | 5,722.28 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 347,349 | 94,722 | 347,349 | 94,722 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 347,184 | 94,548 | 347,184 | 94,548 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,449,974 | 6,197,347 | 645.00 | 619.73 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 445,757 | 193,130 | 13,929.91 | 6,035.31 |
| deque | stable | 10,000 | len | 1 / call | 1 | 345,481 | 92,854 | 345,481 | 92,854 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 975,502 | 719,647 | 30,484.44 | 22,488.97 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 510,906 | 255,051 | 510,906 | 255,051 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 817,211 | 561,356 | 25,537.84 | 17,542.38 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 510,936 | 255,081 | 510,936 | 255,081 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 64,707,465 | 59,593,327 | 6,470.75 | 5,959.33 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 976,600 | 720,745 | 30,518.75 | 22,523.28 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 839,363 | 583,508 | 839,363 | 583,508 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 976,996 | 721,141 | 30,531.12 | 22,535.66 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 510,460 | 254,605 | 510,460 | 254,605 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 346,650 | 94,023 | 346,650 | 94,023 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 436,047 | 183,306 | 13,626.47 | 5,728.31 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 350,635 | 98,008 | 43,829.38 | 12,251 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 763,619 | 507,764 | 2,982.89 | 1,983.45 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 682,258 | 426,403 | 21,320.56 | 13,325.09 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 510,389 | 254,534 | 510,389 | 254,534 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 346,961 | 94,334 | 346,961 | 94,334 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 346,935 | 94,308 | 346,935 | 94,308 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,082,062 | 829,553 | 33,814.44 | 25,923.53 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 427,921 | 175,294 | 427,921 | 175,294 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 345,688 | 93,061 | 345,688 | 93,061 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 345,474 | 92,847 | 345,474 | 92,847 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,703,410 | 31,450,783 | 634.06 | 629.00 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,978,277 | 62,725,650 | 629.78 | 627.26 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,703,403 | 31,450,776 | 634.06 | 629.00 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,978,270 | 62,725,643 | 629.78 | 627.26 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,703,667 | 31,451,057 | 634.06 | 629.01 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,978,534 | 62,725,924 | 629.79 | 627.26 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 346,270 | 93,643 | 346,270 | 93,643 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 526,630 | 274,003 | 16,457.19 | 8,562.59 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 62,077,542 | 61,824,915 | 620.78 | 618.25 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 365,663 | 113,036 | 11,426.97 | 3,532.38 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 514,221 | 261,480 | 16,069.41 | 8,171.25 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 427,623 | 174,996 | 427,623 | 174,996 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 427,458 | 174,822 | 427,458 | 174,822 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,978,264 | 60,725,637 | 609.78 | 607.26 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 526,031 | 273,404 | 16,438.47 | 8,543.88 |
| deque | stable | 100,000 | len | 1 / call | 1 | 345,481 | 92,854 | 345,481 | 92,854 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 1,055,836 | 799,981 | 32,994.88 | 24,999.41 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 510,906 | 255,051 | 510,906 | 255,051 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 897,545 | 641,690 | 28,048.28 | 20,052.81 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 510,936 | 255,081 | 510,936 | 255,081 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 673,710,220 | 623,590,428 | 6,737.10 | 6,235.90 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 976,912 | 721,057 | 30,528.50 | 22,533.03 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 670,450 | 414,595 | 670,450 | 414,595 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 977,308 | 721,453 | 30,540.88 | 22,545.41 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 510,460 | 254,605 | 510,460 | 254,605 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 346,650 | 94,023 | 346,650 | 94,023 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 514,414 | 261,673 | 16,075.44 | 8,177.28 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 350,635 | 98,008 | 43,829.38 | 12,251 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 846,291 | 590,436 | 3,305.82 | 2,306.39 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 762,592 | 506,737 | 23,831 | 15,835.53 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 510,389 | 254,534 | 510,389 | 254,534 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 264,352 | 12,054 | 264,352 | 12,054 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 341,690 | 89,392 | 10,677.81 | 2,793.50 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 266,389 | 14,091 | 266,389 | 14,091 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 264,639 | 12,341 | 264,639 | 12,341 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 264,300 | 12,002 | 264,300 | 12,002 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 292,367 | 40,069 | 5,732.69 | 785.67 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 317,247 | 64,949 | 3,172.47 | 649.49 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 292,360 | 40,062 | 5,732.55 | 785.53 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 317,240 | 64,942 | 3,172.40 | 649.42 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 292,382 | 40,084 | 5,732.98 | 785.96 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 317,262 | 64,964 | 3,172.62 | 649.64 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 265,327 | 13,029 | 265,327 | 13,029 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 281,955 | 29,657 | 8,811.09 | 926.78 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 315,444 | 63,146 | 3,154.44 | 631.46 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 281,289 | 28,991 | 8,790.28 | 905.97 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 271,465 | 19,167 | 8,483.28 | 598.97 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 266,228 | 13,930 | 266,228 | 13,930 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 265,943 | 13,645 | 265,943 | 13,645 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 315,227 | 62,929 | 3,152.27 | 629.29 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 281,374 | 29,076 | 8,792.94 | 908.62 |
| history-ring | retained | 100 | len | 1 / call | 1 | 264,307 | 12,009 | 264,307 | 12,009 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 264,419 | 12,121 | 264,419 | 12,121 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 264,428 | 12,130 | 264,428 | 12,130 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 972,751 | 717,317 | 9,727.51 | 7,173.17 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 660,573 | 405,021 | 20,642.91 | 12,656.91 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 429,809 | 174,226 | 429,809 | 174,226 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 265,696 | 13,398 | 265,696 | 13,398 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 271,639 | 19,341 | 8,488.72 | 604.41 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 268,202 | 15,904 | 33,525.25 | 1,988 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 264,472 | 12,174 | 264,472 | 12,174 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 437,864 | 185,684 | 13,683.25 | 5,802.62 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 266,751 | 14,453 | 266,751 | 14,453 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 264,639 | 12,341 | 264,639 | 12,341 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 264,420 | 12,122 | 264,420 | 12,122 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,826,789 | 2,574,491 | 565.24 | 514.80 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,466,509 | 5,214,211 | 546.65 | 521.42 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,826,782 | 2,574,484 | 565.24 | 514.79 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,466,502 | 5,214,204 | 546.65 | 521.42 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,827,039 | 2,574,758 | 565.29 | 514.85 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,466,759 | 5,214,478 | 546.68 | 521.45 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 265,327 | 13,029 | 265,327 | 13,029 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 282,317 | 30,019 | 8,822.41 | 938.09 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,375,606 | 5,123,308 | 537.56 | 512.33 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 281,289 | 28,991 | 8,790.28 | 905.97 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 271,740 | 19,442 | 8,491.88 | 607.56 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 266,590 | 14,292 | 266,590 | 14,292 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 266,305 | 14,007 | 266,305 | 14,007 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,266,489 | 5,014,191 | 526.65 | 501.42 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 281,736 | 29,438 | 8,804.25 | 919.94 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 264,427 | 12,129 | 264,427 | 12,129 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 264,419 | 12,121 | 264,419 | 12,121 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 264,428 | 12,130 | 264,428 | 12,130 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 55,388,481 | 50,279,735 | 5,538.85 | 5,027.97 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 824,117 | 568,679 | 25,753.66 | 17,771.22 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 679,780 | 424,197 | 679,780 | 424,197 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 265,696 | 13,398 | 265,696 | 13,398 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 271,914 | 19,616 | 8,497.31 | 613 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 348,202 | 95,904 | 43,525.25 | 11,988 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 264,472 | 12,174 | 264,472 | 12,174 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,488,724 | 1,236,544 | 46,522.62 | 38,642 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 427,113 | 174,815 | 427,113 | 174,815 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 264,639 | 12,341 | 264,639 | 12,341 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 264,420 | 12,122 | 264,420 | 12,122 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,429,915 | 26,177,617 | 528.59 | 523.54 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,592,343 | 52,340,045 | 525.92 | 523.40 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,429,908 | 26,177,610 | 528.59 | 523.54 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,592,336 | 52,340,038 | 525.92 | 523.40 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,430,165 | 26,177,884 | 528.59 | 523.55 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,592,593 | 52,340,312 | 525.93 | 523.40 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 265,327 | 13,029 | 265,327 | 13,029 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 442,679 | 190,381 | 13,833.72 | 5,949.41 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,691,440 | 51,439,142 | 516.91 | 514.39 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 281,289 | 28,991 | 8,790.28 | 905.97 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 431,661 | 179,363 | 13,489.41 | 5,605.09 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 426,952 | 174,654 | 426,952 | 174,654 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 426,667 | 174,369 | 426,667 | 174,369 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,592,323 | 50,340,025 | 505.92 | 503.40 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 442,098 | 189,800 | 13,815.56 | 5,931.25 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 264,427 | 12,129 | 264,427 | 12,129 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 264,419 | 12,121 | 264,419 | 12,121 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 264,428 | 12,130 | 264,428 | 12,130 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 598,586,659 | 548,521,011 | 5,985.87 | 5,485.21 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 984,939 | 729,501 | 30,779.34 | 22,796.91 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 589,809 | 334,226 | 589,809 | 334,226 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 265,696 | 13,398 | 265,696 | 13,398 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 431,835 | 179,537 | 13,494.84 | 5,610.53 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 348,202 | 95,904 | 43,525.25 | 11,988 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 345,406 | 92,779 | 345,406 | 92,779 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 421,540 | 168,913 | 13,173.12 | 5,278.53 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 347,371 | 94,744 | 347,371 | 94,744 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 345,693 | 93,066 | 345,693 | 93,066 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 345,354 | 92,727 | 345,354 | 92,727 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 378,461 | 125,834 | 7,420.80 | 2,467.33 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 408,349 | 155,722 | 4,083.49 | 1,557.22 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 378,454 | 125,827 | 7,420.67 | 2,467.20 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 408,342 | 155,715 | 4,083.42 | 1,557.15 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 378,476 | 125,849 | 7,421.10 | 2,467.63 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 408,364 | 155,737 | 4,083.64 | 1,557.37 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 346,293 | 93,666 | 346,293 | 93,666 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 366,073 | 113,446 | 11,439.78 | 3,545.19 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 406,546 | 153,919 | 4,065.46 | 1,539.19 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 365,495 | 112,868 | 11,421.72 | 3,527.12 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 354,078 | 101,343 | 11,064.94 | 3,166.97 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 347,106 | 94,479 | 347,106 | 94,479 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 346,941 | 94,305 | 346,941 | 94,305 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 406,329 | 153,702 | 4,063.29 | 1,537.02 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 365,492 | 112,865 | 11,421.62 | 3,527.03 |
| history-ring | stable | 100 | len | 1 / call | 1 | 345,361 | 92,734 | 345,361 | 92,734 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 345,473 | 92,846 | 345,473 | 92,846 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 345,482 | 92,855 | 345,482 | 92,855 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 1,179,047 | 923,284 | 11,790.47 | 9,232.84 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 810,929 | 555,048 | 25,341.53 | 17,345.25 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 510,589 | 254,677 | 510,589 | 254,677 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 346,662 | 94,035 | 346,662 | 94,035 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 354,252 | 101,517 | 11,070.38 | 3,172.41 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 350,758 | 98,017 | 43,844.75 | 12,252.12 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 345,526 | 92,899 | 345,526 | 92,899 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 594,150 | 341,641 | 18,567.19 | 10,676.28 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 347,645 | 95,018 | 347,645 | 95,018 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 345,693 | 93,066 | 345,693 | 93,066 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 345,474 | 92,847 | 345,474 | 92,847 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,494,131 | 3,241,504 | 698.69 | 648.17 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,640,019 | 6,387,392 | 664.00 | 638.74 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,494,124 | 3,241,497 | 698.69 | 648.17 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,640,012 | 6,387,385 | 664.00 | 638.74 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,494,381 | 3,241,771 | 698.74 | 648.22 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,640,269 | 6,387,659 | 664.03 | 638.77 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 346,293 | 93,666 | 346,293 | 93,666 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 446,347 | 193,720 | 13,948.34 | 6,053.75 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,549,116 | 6,296,489 | 654.91 | 629.65 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 365,495 | 112,868 | 11,421.72 | 3,527.12 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 435,883 | 183,142 | 13,621.34 | 5,723.19 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 347,380 | 94,753 | 347,380 | 94,753 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 347,215 | 94,579 | 347,215 | 94,579 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,439,999 | 6,187,372 | 644.00 | 618.74 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 445,766 | 193,139 | 13,930.19 | 6,035.59 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 345,481 | 92,854 | 345,481 | 92,854 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 345,473 | 92,846 | 345,473 | 92,846 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 345,482 | 92,855 | 345,482 | 92,855 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 59,071,898 | 53,956,572 | 5,907.19 | 5,395.66 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 973,874 | 718,107 | 30,433.56 | 22,440.84 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 839,459 | 583,547 | 839,459 | 583,547 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 346,662 | 94,035 | 346,662 | 94,035 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 436,057 | 183,316 | 13,626.78 | 5,728.62 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 350,644 | 98,017 | 43,830.50 | 12,252.12 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 345,526 | 92,899 | 345,526 | 92,899 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,082,370 | 829,861 | 33,824.06 | 25,933.16 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 427,919 | 175,292 | 427,919 | 175,292 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 345,693 | 93,066 | 345,693 | 93,066 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 345,474 | 92,847 | 345,474 | 92,847 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,653,441 | 31,400,814 | 633.06 | 628.00 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,878,309 | 62,625,682 | 628.78 | 626.26 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,653,434 | 31,400,807 | 633.06 | 628.00 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,878,302 | 62,625,675 | 628.78 | 626.26 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,653,691 | 31,401,081 | 633.06 | 628.01 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,878,559 | 62,625,949 | 628.79 | 626.26 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 346,293 | 93,666 | 346,293 | 93,666 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 526,621 | 273,994 | 16,456.91 | 8,562.31 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,977,406 | 61,724,779 | 619.77 | 617.25 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 365,495 | 112,868 | 11,421.72 | 3,527.12 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 514,249 | 261,508 | 16,070.28 | 8,172.12 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 427,654 | 175,027 | 427,654 | 175,027 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 427,489 | 174,853 | 427,489 | 174,853 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,878,289 | 60,625,662 | 608.78 | 606.26 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 526,040 | 273,413 | 16,438.75 | 8,544.16 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 345,481 | 92,854 | 345,481 | 92,854 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 345,473 | 92,846 | 345,473 | 92,846 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 345,482 | 92,855 | 345,482 | 92,855 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 617,295,994 | 567,165,862 | 6,172.96 | 5,671.66 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 1,054,520 | 798,753 | 32,953.75 | 24,961.03 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 670,589 | 414,677 | 670,589 | 414,677 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 346,662 | 94,035 | 346,662 | 94,035 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 514,423 | 261,682 | 16,075.72 | 8,177.56 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 350,644 | 98,017 | 43,830.50 | 12,252.12 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 290,624 | 38,326 | 290,624 | 38,326 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 413,482 | 160,348 | 4,134.82 | 1,603.48 |
| map | retained | 100 | any_first | 1 / entries | 1 | 290,651 | 38,353 | 290,651 | 38,353 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 414,401 | 161,267 | 4,144.01 | 1,612.67 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 8,500,875 | 8,245,430 | 85,008.75 | 82,454.30 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 3,382,098 | 3,126,653 | 105,690.56 | 97,707.91 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 324,795 | 72,497 | 12,991.80 | 2,899.88 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 272,862 | 20,564 | 272,862 | 20,564 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 276,297 | 23,999 | 276,297 | 23,999 |
| map | retained | 100 | copied | 100 / entries | 1 | 6,473,974 | 6,215,420 | 64,739.74 | 62,154.20 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 6,423,954 | 6,167,424 | 64,239.54 | 61,674.24 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 301,318 | 49,020 | 12,052.72 | 1,960.80 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 318,735 | 66,437 | 12,749.40 | 2,657.48 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 470,657 | 215,212 | 470,657 | 215,212 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 288,047 | 32,602 | 288,047 | 32,602 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,827,339 | 1,570,964 | 57,104.34 | 49,092.62 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,958,293 | 1,702,848 | 61,196.66 | 53,214 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 2,316,518 | 2,061,073 | 72,391.19 | 64,408.53 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 3,386,888 | 3,128,624 | 33,868.88 | 31,286.24 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 3,316,521 | 3,060,281 | 33,165.21 | 30,602.81 |
| map | retained | 100 | find_first | 1 / entries | 1 | 290,641 | 38,343 | 290,641 | 38,343 |
| map | retained | 100 | find_last | 100 / entries | 1 | 414,137 | 161,003 | 4,141.37 | 1,610.03 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 345,082 | 92,784 | 6,766.31 | 1,819.29 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 414,284 | 161,150 | 4,142.84 | 1,611.50 |
| map | retained | 100 | first | 1 / calls | 1 | 291,141 | 38,843 | 291,141 | 38,843 |
| map | retained | 100 | fold | 100 / entries | 1 | 422,308 | 169,174 | 4,223.08 | 1,691.74 |
| map | retained | 100 | for_each | 100 / entries | 1 | 414,468 | 161,334 | 4,144.68 | 1,613.34 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 5,967,300 | 5,709,020 | 59,673 | 57,090.20 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 656,813 | 403,679 | 20,525.41 | 12,614.97 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 277,187 | 24,889 | 277,187 | 24,889 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 277,053 | 24,755 | 277,053 | 24,755 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 276,218 | 23,920 | 276,218 | 23,920 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 276,350 | 24,052 | 276,350 | 24,052 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 465,283 | 209,838 | 465,283 | 209,838 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 468,289 | 212,844 | 468,289 | 212,844 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 264,475 | 12,177 | 264,475 | 12,177 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 318,902 | 66,604 | 12,756.08 | 2,664.16 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 416,226 | 163,092 | 4,162.26 | 1,630.92 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 319,987 | 67,689 | 9,999.59 | 2,115.28 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 325,567 | 73,269 | 10,173.97 | 2,289.66 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 420,803 | 167,669 | 4,208.03 | 1,676.69 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 329,929 | 77,631 | 10,310.28 | 2,425.97 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 349,469 | 97,171 | 3,494.69 | 971.71 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 298,650 | 46,352 | 9,332.81 | 1,448.50 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 308,085 | 55,787 | 12,323.40 | 2,231.48 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 302,403 | 50,105 | 12,096.12 | 2,004.20 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 355,354 | 103,056 | 3,553.54 | 1,030.56 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 307,967 | 55,669 | 9,623.97 | 1,739.66 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 302,347 | 50,049 | 12,093.88 | 2,001.96 |
| map | retained | 100 | last | 1 / calls | 1 | 297,013 | 44,715 | 297,013 | 44,715 |
| map | retained | 100 | len | 1 / calls | 1 | 264,473 | 12,175 | 264,473 | 12,175 |
| map | retained | 100 | new | 1 / calls | 1 | 578,475 | 321,158 | 578,475 | 321,158 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 515,448 | 260,003 | 515,448 | 260,003 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 504,845 | 249,400 | 504,845 | 249,400 |
| map | retained | 100 | populate | 100 / entry | 1 | 5,679,204 | 5,423,127 | 56,792.04 | 54,231.27 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 464,590 | 209,145 | 464,590 | 209,145 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 467,596 | 212,151 | 467,596 | 212,151 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 345,146 | 92,848 | 13,805.84 | 3,713.92 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 337,157 | 84,859 | 13,486.28 | 3,394.36 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 308,354 | 56,056 | 12,334.16 | 2,242.24 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 302,173 | 49,875 | 12,086.92 | 1,995 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 341,520 | 89,222 | 13,660.80 | 3,568.88 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 333,655 | 81,357 | 13,346.20 | 3,254.28 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 579,640 | 324,195 | 579,640 | 324,195 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 291,892 | 36,447 | 291,892 | 36,447 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 470,604 | 215,159 | 470,604 | 215,159 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 287,986 | 32,541 | 287,986 | 32,541 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 6,888,948 | 6,633,503 | 68,889.48 | 66,335.03 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 1,980,891 | 1,725,446 | 61,902.84 | 53,920.19 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 305,316 | 53,018 | 9,541.12 | 1,656.81 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 325,335 | 73,037 | 10,166.72 | 2,282.41 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 304,830 | 52,532 | 9,525.94 | 1,641.62 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 304,820 | 52,522 | 9,525.62 | 1,641.31 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 324,447 | 72,149 | 10,138.97 | 2,254.66 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 324,306 | 72,008 | 10,134.56 | 2,250.25 |
| map | retained | 100 | storage | 1 / calls | 1 | 262,988 | 10,690 | 262,988 | 10,690 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 466,740 | 211,295 | 466,740 | 211,295 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 468,323 | 212,878 | 468,323 | 212,878 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 581,096 | 325,651 | 581,096 | 325,651 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 291,896 | 36,451 | 291,896 | 36,451 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 581,058 | 325,613 | 581,058 | 325,613 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 291,887 | 36,442 | 291,887 | 36,442 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 2,317,340 | 2,061,895 | 72,416.88 | 64,434.22 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 514,374 | 261,240 | 5,143.74 | 2,612.40 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 351,631 | 99,333 | 10,988.47 | 3,104.16 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 300,839 | 48,541 | 12,033.56 | 1,941.64 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 318,409 | 66,111 | 12,736.36 | 2,644.44 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 470,651 | 215,206 | 470,651 | 215,206 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 486,905 | 231,460 | 486,905 | 231,460 |
| map | retained | 100 | values_full | 100 / entries | 1 | 415,292 | 162,158 | 4,152.92 | 1,621.58 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 319,393 | 67,095 | 9,981.03 | 2,096.72 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 318,262 | 65,964 | 12,730.48 | 2,638.56 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 373,246 | 120,948 | 373,246 | 120,948 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 19,219,728 | 18,960,838 | 1,921.97 | 1,896.08 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 373,273 | 120,975 | 373,273 | 120,975 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 19,309,747 | 19,050,857 | 1,930.97 | 1,905.09 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 1,673,497,998 | 1,670,943,548 | 167,349.80 | 167,094.35 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 7,189,738 | 6,934,293 | 224,679.31 | 216,696.66 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 752,231 | 499,933 | 23,507.22 | 15,622.91 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 521,638 | 269,344 | 521,638 | 269,344 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 519,537 | 267,243 | 519,537 | 267,243 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 867,290,110 | 867,024,822 | 86,729.01 | 86,702.48 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 836,100,372 | 833,461,471 | 83,610.04 | 83,346.15 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 638,088 | 385,790 | 19,940.25 | 12,055.94 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 745,947 | 493,649 | 23,310.84 | 15,426.53 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 874,469 | 619,024 | 874,469 | 619,024 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 535,188 | 279,743 | 535,188 | 279,743 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 4,124,868 | 3,865,947 | 128,902.12 | 120,810.84 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,140,646 | 2,885,201 | 98,145.19 | 90,162.53 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 3,580,040 | 3,323,646 | 111,876.25 | 103,863.94 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 430,590,840 | 430,325,892 | 43,059.08 | 43,032.59 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 423,800,921 | 421,184,004 | 42,380.09 | 42,118.40 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 373,263 | 120,965 | 373,263 | 120,965 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 19,299,583 | 19,040,693 | 1,929.96 | 1,904.07 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 10,295,245 | 10,036,007 | 2,058.64 | 2,006.80 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 19,299,730 | 19,040,840 | 1,929.97 | 1,904.08 |
| map | retained | 10,000 | first | 1 / calls | 1 | 373,763 | 121,465 | 373,763 | 121,465 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 20,119,545 | 19,860,655 | 2,011.95 | 1,986.07 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 19,389,005 | 19,130,115 | 1,938.90 | 1,913.01 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 855,501,014 | 855,234,681 | 85,550.10 | 85,523.47 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 2,055,865 | 1,800,132 | 64,245.78 | 56,254.12 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 605,572 | 353,274 | 605,572 | 353,274 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 605,684 | 353,390 | 605,684 | 353,390 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 519,456 | 267,162 | 519,456 | 267,162 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 519,342 | 267,044 | 519,342 | 267,044 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 871,632 | 616,187 | 871,632 | 616,187 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 880,076 | 624,631 | 880,076 | 624,631 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 264,484 | 12,186 | 264,484 | 12,186 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 746,170 | 493,872 | 23,317.81 | 15,433.50 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 19,509,563 | 19,250,673 | 1,950.96 | 1,925.07 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 573,900 | 321,602 | 17,934.38 | 10,050.06 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 756,742 | 504,444 | 23,648.19 | 15,763.88 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 20,229,340 | 19,970,763 | 2,022.93 | 1,997.08 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 760,331 | 508,033 | 23,760.34 | 15,876.03 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 11,856,027 | 11,597,200 | 1,185.60 | 1,159.72 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 470,500 | 218,202 | 14,703.12 | 6,818.81 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 664,152 | 411,858 | 20,754.75 | 12,870.56 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 639,453 | 387,159 | 19,982.91 | 12,098.72 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 12,153,181 | 11,894,368 | 1,215.32 | 1,189.44 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 658,280 | 405,982 | 20,571.25 | 12,686.94 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 639,434 | 387,136 | 19,982.31 | 12,098 |
| map | retained | 10,000 | last | 1 / calls | 1 | 652,526 | 400,228 | 652,526 | 400,228 |
| map | retained | 10,000 | len | 1 / calls | 1 | 264,482 | 12,184 | 264,482 | 12,184 |
| map | retained | 10,000 | new | 1 / calls | 1 | 578,473 | 321,149 | 578,473 | 321,149 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 740,616 | 485,171 | 740,616 | 485,171 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 1,076,701 | 821,256 | 1,076,701 | 821,256 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 787,000,871 | 781,732,370 | 78,700.09 | 78,173.24 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 870,939 | 615,494 | 870,939 | 615,494 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 879,383 | 623,938 | 879,383 | 623,938 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 808,586 | 556,292 | 25,268.31 | 17,384.12 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 782,617 | 530,319 | 24,456.78 | 16,572.47 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 664,458 | 412,164 | 20,764.31 | 12,880.12 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 638,845 | 386,551 | 19,963.91 | 12,079.72 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 804,202 | 551,908 | 25,131.31 | 17,247.12 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 778,029 | 525,735 | 24,313.41 | 16,429.22 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 1,053,944 | 798,499 | 1,053,944 | 798,499 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 566,515 | 311,070 | 566,515 | 311,070 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 874,416 | 618,971 | 874,416 | 618,971 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 535,127 | 279,682 | 535,127 | 279,682 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 1,201,403,650 | 1,198,817,136 | 120,140.37 | 119,881.71 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 3,955,793 | 3,700,348 | 123,618.53 | 115,635.88 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 652,427 | 400,129 | 20,388.34 | 12,504.03 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 755,552 | 503,254 | 23,611 | 15,726.69 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 651,941 | 399,643 | 20,373.16 | 12,488.84 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 651,931 | 399,633 | 20,372.84 | 12,488.53 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 755,622 | 503,324 | 23,613.19 | 15,728.88 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 754,523 | 502,225 | 23,578.84 | 15,694.53 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 262,988 | 10,690 | 262,988 | 10,690 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 872,796 | 617,351 | 872,796 | 617,351 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 880,111 | 624,666 | 880,111 | 624,666 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 1,056,468 | 801,023 | 1,056,468 | 801,023 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 566,579 | 311,134 | 566,579 | 311,134 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 1,055,363 | 799,918 | 1,055,363 | 799,918 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 566,511 | 311,066 | 566,511 | 311,066 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 3,586,788 | 3,330,394 | 112,087.12 | 104,074.81 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 29,289,911 | 29,031,021 | 2,928.99 | 2,903.10 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 605,544 | 353,246 | 18,923.25 | 11,038.94 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 637,580 | 385,282 | 19,924.38 | 12,040.06 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 745,394 | 493,096 | 23,293.56 | 15,409.25 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 874,463 | 619,018 | 874,463 | 619,018 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 903,490 | 648,045 | 903,490 | 648,045 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 19,459,129 | 19,200,239 | 1,945.91 | 1,920.02 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 573,306 | 321,008 | 17,915.81 | 10,031.50 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 745,457 | 493,159 | 23,295.53 | 15,411.22 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 456,287 | 203,989 | 456,287 | 203,989 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 177,838,889 | 177,580,187 | 1,778.39 | 1,775.80 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 456,314 | 204,016 | 456,314 | 204,016 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 178,738,908 | 178,480,206 | 1,787.39 | 1,784.80 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 22,501,752,006 | 22,476,718,396 | 225,017.52 | 224,767.18 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 9,773,740 | 9,518,295 | 305,429.38 | 297,446.72 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 1,088,584 | 836,286 | 34,018.25 | 26,133.94 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 532,391 | 280,097 | 532,391 | 280,097 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 606,396 | 354,102 | 606,396 | 354,102 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 9,596,531,866 | 9,596,265,830 | 95,965.32 | 95,962.66 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 9,186,223,657 | 9,160,369,475 | 91,862.24 | 91,603.69 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 810,303 | 558,005 | 25,321.97 | 17,437.66 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 1,081,995 | 829,697 | 33,812.34 | 25,928.03 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 897,216 | 641,771 | 897,216 | 641,771 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 617,117 | 361,672 | 617,117 | 361,672 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 11,576,276 | 11,314,861 | 361,758.62 | 353,589.41 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,786,538 | 3,531,093 | 118,329.31 | 110,346.66 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 4,062,309 | 3,805,915 | 126,947.16 | 118,934.84 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 4,817,975,052 | 4,817,708,793 | 48,179.75 | 48,177.09 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 4,894,068,581 | 4,868,399,320 | 48,940.69 | 48,683.99 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 456,304 | 204,006 | 456,304 | 204,006 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 178,638,744 | 178,380,042 | 1,786.39 | 1,783.80 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 94,385,382 | 94,126,662 | 1,887.67 | 1,882.50 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 178,638,891 | 178,380,189 | 1,786.39 | 1,783.80 |
| map | retained | 100,000 | first | 1 / calls | 1 | 456,804 | 204,506 | 456,804 | 204,506 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 186,838,706 | 186,580,004 | 1,868.39 | 1,865.80 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 179,538,166 | 179,279,464 | 1,795.38 | 1,792.79 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 9,429,636,836 | 9,429,370,788 | 94,296.37 | 94,293.71 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 6,775,169 | 6,516,642 | 211,724.03 | 203,645.06 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 617,642 | 365,344 | 617,642 | 365,344 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 617,752 | 365,458 | 617,752 | 365,458 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 606,313 | 354,019 | 606,313 | 354,019 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 606,201 | 353,903 | 606,201 | 353,903 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 894,780 | 639,335 | 894,780 | 639,335 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 961,702 | 706,257 | 961,702 | 706,257 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 264,484 | 12,186 | 264,484 | 12,186 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 1,082,218 | 829,920 | 33,819.31 | 25,935 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 180,738,724 | 180,480,022 | 1,807.39 | 1,804.80 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 648,364 | 396,066 | 20,261.38 | 12,377.06 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 943,771 | 691,473 | 29,492.84 | 21,608.53 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 183,594,032 | 183,334,772 | 1,835.94 | 1,833.35 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 931,606 | 679,308 | 29,112.69 | 21,228.38 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 108,644,985 | 108,386,581 | 1,086.45 | 1,083.87 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 546,574 | 294,276 | 17,080.44 | 9,196.12 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 848,743 | 596,449 | 26,523.22 | 18,639.03 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 811,126 | 558,832 | 25,347.69 | 17,463.50 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 113,912,629 | 113,654,080 | 1,139.13 | 1,136.54 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 747,771 | 495,473 | 23,367.84 | 15,483.53 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 811,649 | 559,351 | 25,364.03 | 17,479.72 |
| map | retained | 100,000 | last | 1 / calls | 1 | 736,293 | 483,995 | 736,293 | 483,995 |
| map | retained | 100,000 | len | 1 / calls | 1 | 264,482 | 12,184 | 264,482 | 12,184 |
| map | retained | 100,000 | new | 1 / calls | 1 | 578,473 | 321,149 | 578,473 | 321,149 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 941,425 | 685,980 | 941,425 | 685,980 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 1,253,911 | 998,466 | 1,253,911 | 998,466 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 10,446,110,257 | 10,394,411,153 | 104,461.10 | 103,944.11 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 894,087 | 638,642 | 894,087 | 638,642 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 961,009 | 705,564 | 961,009 | 705,564 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 1,176,618 | 924,324 | 36,769.31 | 28,885.12 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 1,141,867 | 889,569 | 35,683.34 | 27,799.03 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 849,095 | 596,801 | 26,534.22 | 18,650.03 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 810,970 | 558,676 | 25,342.81 | 17,458.62 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 1,172,499 | 920,205 | 36,640.59 | 28,756.41 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 1,136,965 | 884,671 | 35,530.16 | 27,645.97 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 1,112,291 | 856,846 | 1,112,291 | 856,846 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 658,478 | 403,033 | 658,478 | 403,033 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 897,163 | 641,718 | 897,163 | 641,718 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 617,056 | 361,611 | 617,056 | 361,611 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 14,810,527,787 | 14,785,181,227 | 148,105.28 | 147,851.81 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 5,194,046 | 4,938,601 | 162,313.94 | 154,331.28 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 758,490 | 506,192 | 23,702.81 | 15,818.50 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 943,558 | 691,260 | 29,486.19 | 21,601.88 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 758,004 | 505,706 | 23,687.62 | 15,803.31 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 757,994 | 505,696 | 23,687.31 | 15,803 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 942,651 | 690,353 | 29,457.84 | 21,573.53 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 942,529 | 690,231 | 29,454.03 | 21,569.72 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 262,988 | 10,690 | 262,988 | 10,690 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 896,827 | 641,382 | 896,827 | 641,382 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 961,738 | 706,293 | 961,738 | 706,293 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 1,113,397 | 857,952 | 1,113,397 | 857,952 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 658,796 | 403,351 | 658,796 | 403,351 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 1,114,299 | 858,854 | 1,114,299 | 858,854 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 658,475 | 403,030 | 658,475 | 403,030 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 4,069,185 | 3,812,791 | 127,162.03 | 119,149.72 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 278,539,072 | 278,280,370 | 2,785.39 | 2,782.80 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 680,008 | 427,710 | 21,250.25 | 13,365.94 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 809,795 | 557,497 | 25,306.09 | 17,421.78 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 1,081,672 | 829,374 | 33,802.25 | 25,917.94 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 897,210 | 641,765 | 897,210 | 641,765 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 984,409 | 728,964 | 984,409 | 728,964 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 180,238,290 | 179,979,588 | 1,802.38 | 1,799.80 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 647,770 | 395,472 | 20,242.81 | 12,358.50 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 1,081,505 | 829,207 | 33,797.03 | 25,912.72 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 455,247 | 202,475 | 455,247 | 202,475 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 579,641 | 326,033 | 5,796.41 | 3,260.33 |
| map | stable | 100 | any_first | 1 / entries | 1 | 455,274 | 202,502 | 455,274 | 202,502 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 580,560 | 326,952 | 5,805.60 | 3,269.52 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 8,952,882 | 8,697,021 | 89,528.82 | 86,970.21 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 3,715,132 | 3,459,271 | 116,097.88 | 108,102.22 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 489,771 | 236,999 | 19,590.84 | 9,479.96 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 437,968 | 185,196 | 437,968 | 185,196 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 441,403 | 188,631 | 441,403 | 188,631 |
| map | stable | 100 | copied | 100 / entries | 1 | 6,972,088 | 6,713,180 | 69,720.88 | 67,131.80 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 6,826,490 | 6,569,492 | 68,264.90 | 65,694.92 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 466,819 | 214,047 | 18,672.76 | 8,561.88 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 483,746 | 230,974 | 19,349.84 | 9,238.96 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 634,714 | 378,853 | 634,714 | 378,853 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 452,855 | 196,994 | 452,855 | 196,994 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 2,035,145 | 1,778,291 | 63,598.28 | 55,571.59 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 2,238,047 | 1,982,186 | 69,938.97 | 61,943.31 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,582,361 | 2,326,500 | 80,698.78 | 72,703.12 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 3,833,133 | 3,574,504 | 38,331.33 | 35,745.04 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 3,684,412 | 3,427,693 | 36,844.12 | 34,276.93 |
| map | stable | 100 | find_first | 1 / entries | 1 | 455,264 | 202,492 | 455,264 | 202,492 |
| map | stable | 100 | find_last | 100 / entries | 1 | 580,296 | 326,688 | 5,802.96 | 3,266.88 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 510,473 | 257,701 | 10,009.27 | 5,052.96 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 580,443 | 326,835 | 5,804.43 | 3,268.35 |
| map | stable | 100 | first | 1 / calls | 1 | 455,764 | 202,992 | 455,764 | 202,992 |
| map | stable | 100 | fold | 100 / entries | 1 | 588,467 | 334,859 | 5,884.67 | 3,348.59 |
| map | stable | 100 | for_each | 100 / entries | 1 | 580,627 | 327,019 | 5,806.27 | 3,270.19 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 6,474,065 | 6,215,325 | 64,740.65 | 62,153.25 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 911,167 | 657,559 | 28,473.97 | 20,548.72 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 442,007 | 189,235 | 442,007 | 189,235 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 442,107 | 189,335 | 442,107 | 189,335 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 441,324 | 188,552 | 441,324 | 188,552 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 441,222 | 188,450 | 441,222 | 188,450 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 629,228 | 373,367 | 629,228 | 373,367 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 632,234 | 376,373 | 632,234 | 376,373 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 345,525 | 92,889 | 345,525 | 92,889 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 483,913 | 231,141 | 19,356.52 | 9,245.64 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 582,385 | 328,777 | 5,823.85 | 3,287.77 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 484,994 | 232,222 | 15,156.06 | 7,256.94 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 490,567 | 237,795 | 15,330.22 | 7,431.09 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 586,942 | 333,334 | 5,869.42 | 3,333.34 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 494,916 | 242,144 | 15,466.12 | 7,567 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 516,853 | 264,081 | 5,168.53 | 2,640.81 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 464,147 | 211,375 | 14,504.59 | 6,605.47 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 473,789 | 221,017 | 18,951.56 | 8,840.68 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 468,138 | 215,366 | 18,725.52 | 8,614.64 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 522,707 | 269,935 | 5,227.07 | 2,699.35 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 473,433 | 220,661 | 14,794.78 | 6,895.66 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 467,848 | 215,076 | 18,713.92 | 8,603.04 |
| map | stable | 100 | last | 1 / calls | 1 | 461,342 | 208,570 | 461,342 | 208,570 |
| map | stable | 100 | len | 1 / calls | 1 | 345,523 | 92,887 | 345,523 | 92,887 |
| map | stable | 100 | new | 1 / calls | 1 | 896,076 | 638,316 | 896,076 | 638,316 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 682,290 | 426,429 | 682,290 | 426,429 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 671,683 | 415,822 | 671,683 | 415,822 |
| map | stable | 100 | populate | 100 / entry | 1 | 6,055,734 | 5,799,454 | 60,557.34 | 57,994.54 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 628,535 | 372,674 | 628,535 | 372,674 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 631,541 | 375,680 | 631,541 | 375,680 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 514,098 | 261,326 | 20,563.92 | 10,453.04 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 505,906 | 253,134 | 20,236.24 | 10,125.36 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 474,019 | 221,247 | 18,960.76 | 8,849.88 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 467,908 | 215,136 | 18,716.32 | 8,605.44 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 510,385 | 257,613 | 20,415.40 | 10,304.52 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 502,638 | 249,866 | 20,105.52 | 9,994.64 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 745,318 | 489,457 | 745,318 | 489,457 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 456,700 | 200,839 | 456,700 | 200,839 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 634,661 | 378,800 | 634,661 | 378,800 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 452,794 | 196,933 | 452,794 | 196,933 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 7,276,306 | 7,020,445 | 72,763.06 | 70,204.45 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 2,249,789 | 1,993,928 | 70,305.91 | 62,310.25 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 470,817 | 218,045 | 14,713.03 | 6,813.91 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 490,335 | 237,563 | 15,322.97 | 7,423.84 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 470,331 | 217,559 | 14,697.84 | 6,798.72 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 470,321 | 217,549 | 14,697.53 | 6,798.41 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 489,447 | 236,675 | 15,295.22 | 7,396.09 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 489,306 | 236,534 | 15,290.81 | 7,391.69 |
| map | stable | 100 | storage | 1 / calls | 1 | 344,038 | 91,402 | 344,038 | 91,402 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 630,797 | 374,936 | 630,797 | 374,936 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 632,268 | 376,407 | 632,268 | 376,407 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 747,938 | 492,077 | 747,938 | 492,077 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 456,938 | 201,077 | 456,938 | 201,077 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 747,670 | 491,809 | 747,670 | 491,809 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 456,695 | 200,834 | 456,695 | 200,834 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,583,132 | 2,327,271 | 80,722.88 | 72,727.22 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 680,533 | 426,925 | 6,805.33 | 4,269.25 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 516,638 | 263,866 | 16,144.94 | 8,245.81 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 466,340 | 213,568 | 18,653.60 | 8,542.72 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 483,416 | 230,644 | 19,336.64 | 9,225.76 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 634,708 | 378,847 | 634,708 | 378,847 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 652,990 | 397,129 | 652,990 | 397,129 |
| map | stable | 100 | values_full | 100 / entries | 1 | 581,451 | 327,843 | 5,814.51 | 3,278.43 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 484,400 | 231,628 | 15,137.50 | 7,238.38 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 483,273 | 230,501 | 19,330.92 | 9,220.04 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 538,710 | 285,938 | 538,710 | 285,938 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 19,686,626 | 19,427,147 | 1,968.66 | 1,942.71 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 538,737 | 285,965 | 538,737 | 285,965 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 19,776,645 | 19,517,166 | 1,977.66 | 1,951.72 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 1,721,638,204 | 1,719,079,583 | 172,163.82 | 171,907.96 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 7,742,185 | 7,486,313 | 241,943.28 | 233,947.28 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 918,443 | 665,671 | 28,701.34 | 20,802.22 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 687,049 | 434,298 | 687,049 | 434,298 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 684,948 | 432,197 | 684,948 | 432,197 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 899,768,304 | 899,502,212 | 89,976.83 | 89,950.22 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 871,095,781 | 868,452,967 | 87,109.58 | 86,845.30 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 805,055 | 552,283 | 25,157.97 | 17,258.84 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 912,179 | 659,407 | 28,505.59 | 20,606.47 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 880,180 | 624,308 | 880,180 | 624,308 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 700,844 | 444,972 | 700,844 | 444,972 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 4,576,309 | 4,315,437 | 143,009.66 | 134,857.41 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 3,449,238 | 3,193,366 | 107,788.69 | 99,792.69 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 3,880,891 | 3,624,026 | 121,277.84 | 113,250.81 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 447,175,917 | 446,909,370 | 44,717.59 | 44,690.94 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 444,179,182 | 441,555,933 | 44,417.92 | 44,155.59 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 538,727 | 285,955 | 538,727 | 285,955 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 19,766,481 | 19,507,002 | 1,976.65 | 1,950.70 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 10,672,935 | 10,413,071 | 2,134.16 | 2,082.20 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 19,766,628 | 19,507,149 | 1,976.66 | 1,950.71 |
| map | stable | 10,000 | first | 1 / calls | 1 | 539,227 | 286,455 | 539,227 | 286,455 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 20,586,443 | 20,326,964 | 2,058.64 | 2,032.70 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 19,855,903 | 19,596,424 | 1,985.59 | 1,959.64 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 875,734,827 | 875,468,597 | 87,573.48 | 87,546.86 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 2,457,568 | 2,200,392 | 76,799 | 68,762.25 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 691,632 | 438,860 | 691,632 | 438,860 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 691,446 | 438,695 | 691,446 | 438,695 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 684,867 | 432,116 | 684,867 | 432,116 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 685,051 | 432,279 | 685,051 | 432,279 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 877,162 | 621,290 | 877,162 | 621,290 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 1,045,083 | 789,211 | 1,045,083 | 789,211 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 345,538 | 92,911 | 345,538 | 92,911 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 912,402 | 659,630 | 28,512.56 | 20,613.44 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 19,976,461 | 19,716,982 | 1,997.65 | 1,971.70 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 739,728 | 486,956 | 23,116.50 | 15,217.38 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 1,002,440 | 749,668 | 31,326.25 | 23,427.12 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 20,698,417 | 20,439,456 | 2,069.84 | 2,043.95 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 1,005,580 | 752,808 | 31,424.38 | 23,525.25 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 12,308,650 | 12,049,349 | 1,230.87 | 1,204.93 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 636,818 | 384,046 | 19,900.56 | 12,001.44 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 830,821 | 578,070 | 25,963.16 | 18,064.69 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 806,122 | 553,371 | 25,191.31 | 17,292.84 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 12,620,998 | 12,361,711 | 1,262.10 | 1,236.17 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 824,019 | 571,247 | 25,750.59 | 17,851.47 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 806,401 | 553,629 | 25,200.03 | 17,300.91 |
| map | stable | 10,000 | last | 1 / calls | 1 | 817,198 | 564,426 | 817,198 | 564,426 |
| map | stable | 10,000 | len | 1 / calls | 1 | 345,536 | 92,909 | 345,536 | 92,909 |
| map | stable | 10,000 | new | 1 / calls | 1 | 896,299 | 638,532 | 896,299 | 638,532 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 908,848 | 652,976 | 908,848 | 652,976 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 1,245,355 | 989,483 | 1,245,355 | 989,483 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 821,584,600 | 816,306,062 | 82,158.46 | 81,630.61 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 876,469 | 620,597 | 876,469 | 620,597 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 1,044,390 | 788,518 | 1,044,390 | 788,518 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 979,933 | 727,182 | 30,622.91 | 22,724.44 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 954,262 | 701,490 | 29,820.69 | 21,921.56 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 831,127 | 578,376 | 25,972.72 | 18,074.25 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 805,514 | 552,763 | 25,172.31 | 17,273.84 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 975,549 | 722,798 | 30,485.91 | 22,587.44 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 949,376 | 696,625 | 29,668 | 21,769.53 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 1,141,177 | 885,305 | 1,141,177 | 885,305 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 731,645 | 475,773 | 731,645 | 475,773 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 880,127 | 624,255 | 880,127 | 624,255 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 700,783 | 444,911 | 700,783 | 444,911 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 1,237,166,605 | 1,234,576,266 | 123,716.66 | 123,457.63 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 4,209,874 | 3,954,002 | 131,558.56 | 123,562.56 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 818,663 | 565,891 | 25,583.22 | 17,684.09 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 1,000,820 | 748,048 | 31,275.62 | 23,376.50 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 818,177 | 565,405 | 25,568.03 | 17,668.91 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 818,167 | 565,395 | 25,567.72 | 17,668.59 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 1,001,320 | 748,548 | 31,291.25 | 23,392.12 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 999,791 | 747,019 | 31,243.47 | 23,344.34 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 344,042 | 91,415 | 344,042 | 91,415 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 878,732 | 622,860 | 878,732 | 622,860 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 1,045,118 | 789,246 | 1,045,118 | 789,246 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 1,142,123 | 886,241 | 1,142,123 | 886,241 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 731,211 | 475,329 | 731,211 | 475,329 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 1,143,530 | 887,658 | 1,143,530 | 887,658 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 731,641 | 475,769 | 731,641 | 475,769 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 3,887,639 | 3,630,774 | 121,488.72 | 113,461.69 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 29,756,809 | 29,497,330 | 2,975.68 | 2,949.73 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 771,372 | 518,600 | 24,105.38 | 16,206.25 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 804,547 | 551,775 | 25,142.09 | 17,242.97 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 911,626 | 658,854 | 28,488.31 | 20,589.19 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 880,174 | 624,302 | 880,174 | 624,302 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 1,071,411 | 815,539 | 1,071,411 | 815,539 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 19,926,027 | 19,666,548 | 1,992.60 | 1,966.65 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 739,134 | 486,362 | 23,097.94 | 15,198.81 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 911,689 | 658,917 | 28,490.28 | 20,591.16 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 622,588 | 369,816 | 622,588 | 369,816 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 179,801,516 | 179,542,340 | 1,798.02 | 1,795.42 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 622,615 | 369,843 | 622,615 | 369,843 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 180,701,535 | 180,442,359 | 1,807.02 | 1,804.42 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 23,137,932,966 | 23,112,858,577 | 231,379.33 | 231,128.59 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 10,105,722 | 9,849,850 | 315,803.81 | 307,807.81 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 1,255,574 | 1,002,802 | 39,236.69 | 31,337.56 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 698,639 | 445,888 | 698,639 | 445,888 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 772,644 | 519,893 | 772,644 | 519,893 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 9,899,242,895 | 9,898,976,373 | 98,992.43 | 98,989.76 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 9,543,115,594 | 9,517,212,099 | 95,431.16 | 95,172.12 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 978,087 | 725,315 | 30,565.22 | 22,666.09 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 1,249,044 | 996,272 | 39,032.62 | 31,133.50 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 1,062,947 | 807,075 | 1,062,947 | 807,075 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 783,610 | 527,738 | 783,610 | 527,738 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 12,091,286 | 11,829,116 | 377,852.69 | 369,659.88 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 4,133,024 | 3,877,152 | 129,157 | 121,161 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 4,412,351 | 4,155,486 | 137,885.97 | 129,858.94 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 4,967,382,757 | 4,967,115,939 | 49,673.83 | 49,671.16 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 5,079,334,120 | 5,053,616,081 | 50,793.34 | 50,536.16 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 622,605 | 369,833 | 622,605 | 369,833 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 180,601,371 | 180,342,195 | 1,806.01 | 1,803.42 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 95,487,061 | 95,227,867 | 1,909.70 | 1,904.52 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 180,601,518 | 180,342,342 | 1,806.02 | 1,803.42 |
| map | stable | 100,000 | first | 1 / calls | 1 | 623,105 | 370,333 | 623,105 | 370,333 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 188,801,333 | 188,542,157 | 1,888.01 | 1,885.42 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 181,500,793 | 181,241,617 | 1,815.01 | 1,812.42 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 9,708,093,647 | 9,707,827,454 | 97,080.94 | 97,078.27 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 7,237,958 | 6,979,058 | 226,186.19 | 218,095.56 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 784,136 | 531,364 | 784,136 | 531,364 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 783,948 | 531,197 | 783,948 | 531,197 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 772,561 | 519,810 | 772,561 | 519,810 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 772,747 | 519,975 | 772,747 | 519,975 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 1,060,624 | 804,752 | 1,060,624 | 804,752 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 1,127,546 | 871,674 | 1,127,546 | 871,674 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 345,538 | 92,911 | 345,538 | 92,911 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 1,249,267 | 996,495 | 39,039.59 | 31,140.47 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 182,701,351 | 182,442,175 | 1,827.01 | 1,824.42 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 815,049 | 562,277 | 25,470.28 | 17,571.16 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 1,109,622 | 856,850 | 34,675.69 | 26,776.56 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 185,802,420 | 185,542,330 | 1,858.02 | 1,855.42 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 1,097,683 | 844,911 | 34,302.59 | 26,403.47 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 111,629,262 | 111,370,384 | 1,116.29 | 1,113.70 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 713,749 | 460,977 | 22,304.66 | 14,405.53 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 1,016,249 | 763,498 | 31,757.78 | 23,859.31 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 978,632 | 725,881 | 30,582.25 | 22,683.78 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 117,118,195 | 116,859,166 | 1,171.18 | 1,168.59 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 914,807 | 662,035 | 28,587.72 | 20,688.59 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 979,433 | 726,661 | 30,607.28 | 22,708.16 |
| map | stable | 100,000 | last | 1 / calls | 1 | 902,716 | 649,944 | 902,716 | 649,944 |
| map | stable | 100,000 | len | 1 / calls | 1 | 345,536 | 92,909 | 345,536 | 92,909 |
| map | stable | 100,000 | new | 1 / calls | 1 | 896,299 | 638,532 | 896,299 | 638,532 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 1,108,108 | 852,236 | 1,108,108 | 852,236 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 1,422,629 | 1,166,757 | 1,422,629 | 1,166,757 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 10,879,060,178 | 10,827,264,505 | 108,790.60 | 108,272.65 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 1,059,931 | 804,059 | 1,059,931 | 804,059 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 1,126,853 | 870,981 | 1,126,853 | 870,981 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 1,348,802 | 1,096,051 | 42,150.06 | 34,251.59 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 1,314,329 | 1,061,557 | 41,072.78 | 33,173.66 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 1,016,601 | 763,850 | 31,768.78 | 23,870.31 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 978,476 | 725,725 | 30,577.38 | 22,678.91 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 1,344,683 | 1,091,932 | 42,021.34 | 34,122.88 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 1,309,149 | 1,056,398 | 40,910.91 | 33,012.44 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 1,200,851 | 944,979 | 1,200,851 | 944,979 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 824,208 | 568,336 | 824,208 | 568,336 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 1,062,894 | 807,022 | 1,062,894 | 807,022 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 783,549 | 527,677 | 783,549 | 527,677 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 15,218,773,930 | 15,193,381,137 | 152,187.74 | 151,933.81 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 5,486,822 | 5,230,950 | 171,463.19 | 163,467.19 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 924,792 | 672,020 | 28,899.75 | 21,000.62 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 1,109,394 | 856,622 | 34,668.56 | 26,769.44 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 924,306 | 671,534 | 28,884.56 | 20,985.44 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 924,296 | 671,524 | 28,884.25 | 20,985.12 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 1,108,502 | 855,730 | 34,640.69 | 26,741.56 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 1,108,365 | 855,593 | 34,636.41 | 26,737.28 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 344,042 | 91,415 | 344,042 | 91,415 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 1,062,783 | 806,911 | 1,062,783 | 806,911 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 1,127,582 | 871,710 | 1,127,582 | 871,710 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 1,286,266 | 1,030,384 | 1,286,266 | 1,030,384 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 824,763 | 568,881 | 824,763 | 568,881 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 1,283,793 | 1,027,921 | 1,283,793 | 1,027,921 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 824,205 | 568,333 | 824,205 | 568,333 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 4,419,223 | 4,162,358 | 138,100.72 | 130,073.69 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 280,501,699 | 280,242,523 | 2,805.02 | 2,802.43 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 846,693 | 593,921 | 26,459.16 | 18,560.03 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 977,579 | 724,807 | 30,549.34 | 22,650.22 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 1,248,721 | 995,949 | 39,022.53 | 31,123.41 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 1,062,941 | 807,069 | 1,062,941 | 807,069 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 1,154,166 | 898,294 | 1,154,166 | 898,294 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 182,200,917 | 181,941,741 | 1,822.01 | 1,819.42 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 814,455 | 561,683 | 25,451.72 | 17,552.59 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 1,248,554 | 995,782 | 39,017.31 | 31,118.19 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 570,691 | 318,393 | 17,834.09 | 9,949.78 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 279,346 | 27,048 | 279,346 | 27,048 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 273,796 | 21,498 | 273,796 | 21,498 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 2,057,215 | 1,800,885 | 64,287.97 | 56,277.66 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 471,618 | 216,111 | 471,618 | 216,111 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 689,535 | 436,401 | 21,547.97 | 13,637.53 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 279,441 | 27,143 | 279,441 | 27,143 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 277,827 | 25,529 | 277,827 | 25,529 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 437,501 | 185,203 | 4,375.01 | 1,852.03 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 436,095 | 183,797 | 4,360.95 | 1,837.97 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 2,413,123 | 2,157,257 | 75,410.09 | 67,414.28 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 559,459 | 303,713 | 559,459 | 303,713 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 264,396 | 12,098 | 264,396 | 12,098 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 285,381 | 33,083 | 285,381 | 33,083 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 338,893 | 86,595 | 10,590.41 | 2,706.09 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 427,619 | 174,485 | 4,276.19 | 1,744.85 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 437,562 | 185,264 | 4,375.62 | 1,852.64 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 426,257 | 173,123 | 4,262.57 | 1,731.23 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 436,069 | 183,771 | 4,360.69 | 1,837.71 |
| node-store | retained | 100 | len | 1 / call | 1 | 264,405 | 12,107 | 264,405 | 12,107 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 6,250,949 | 5,994,719 | 62,509.49 | 59,947.19 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 4,354,171 | 4,098,664 | 136,067.84 | 128,083.25 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 303,051 | 47,523 | 303,051 | 47,523 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 716,823 | 461,440 | 716,823 | 461,440 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 284,439 | 32,141 | 284,439 | 32,141 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 485,425 | 232,862 | 485,425 | 232,862 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 453,162 | 200,853 | 453,162 | 200,853 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 598,176 | 345,042 | 5,981.76 | 3,450.42 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 648,080 | 394,946 | 6,480.80 | 3,949.46 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 445,412 | 193,103 | 445,412 | 193,103 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 259,779 | 7,481 | 259,779 | 7,481 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 2,565,984 | 2,309,652 | 80,187 | 72,176.62 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 450,805 | 198,247 | 450,805 | 198,247 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 524,776 | 272,238 | 524,776 | 272,238 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 6,167,436 | 5,906,886 | 192,732.38 | 184,590.19 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 726,384 | 470,633 | 726,384 | 470,633 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 2,968,225 | 2,710,637 | 92,757.03 | 84,707.41 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 450,900 | 198,342 | 450,900 | 198,342 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 528,781 | 276,243 | 528,781 | 276,243 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 25,431,941 | 25,171,028 | 2,543.19 | 2,517.10 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 25,331,552 | 25,070,639 | 2,533.16 | 2,507.06 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 3,361,736 | 3,105,742 | 105,054.25 | 97,054.44 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 1,172,033 | 915,925 | 1,172,033 | 915,925 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 265,100 | 12,562 | 265,100 | 12,562 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 461,844 | 209,306 | 461,844 | 209,306 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 584,803 | 332,265 | 18,275.09 | 10,383.28 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 29,709,731 | 29,449,409 | 2,970.97 | 2,944.94 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 25,432,002 | 25,171,089 | 2,543.20 | 2,517.11 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 29,609,384 | 29,349,062 | 2,960.94 | 2,934.91 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 25,331,526 | 25,070,613 | 2,533.15 | 2,507.06 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 265,109 | 12,571 | 265,109 | 12,571 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 769,525,474 | 764,349,955 | 76,952.55 | 76,435.00 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 17,719,857 | 17,456,809 | 553,745.53 | 545,525.28 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 504,034 | 248,273 | 504,034 | 248,273 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,546,319 | 1,290,568 | 1,546,319 | 1,290,568 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 460,882 | 208,344 | 460,882 | 208,344 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 647,644 | 395,210 | 647,644 | 395,210 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 710,217 | 457,782 | 710,217 | 457,782 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 77,566,313 | 77,305,868 | 7,756.63 | 7,730.59 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 84,539,739 | 84,279,282 | 8,453.97 | 8,427.93 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 621,755 | 369,331 | 621,755 | 369,331 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 260,483 | 7,945 | 260,483 | 7,945 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 5,451,857 | 5,194,261 | 170,370.53 | 162,320.66 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 529,982 | 277,434 | 529,982 | 277,434 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 523,098 | 270,550 | 523,098 | 270,550 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 13,462,503 | 13,198,870 | 420,703.22 | 412,464.69 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 886,509 | 630,781 | 886,509 | 630,781 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 7,475,154 | 7,214,661 | 233,598.56 | 225,458.16 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 530,077 | 277,529 | 530,077 | 277,529 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 607,506 | 354,958 | 607,506 | 354,958 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 260,880,507 | 260,619,648 | 2,608.81 | 2,606.20 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 259,880,109 | 259,619,237 | 2,598.80 | 2,596.19 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 3,428,824 | 3,172,954 | 107,150.75 | 99,154.81 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 1,333,397 | 1,077,283 | 1,333,397 | 1,077,283 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 265,116 | 12,581 | 265,116 | 12,581 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 542,215 | 289,667 | 542,215 | 289,667 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 667,588 | 415,040 | 20,862.12 | 12,970 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 300,674,863 | 300,414,235 | 3,006.75 | 3,004.14 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 260,880,568 | 260,619,709 | 2,608.81 | 2,606.20 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 299,674,531 | 299,413,890 | 2,996.75 | 2,994.14 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 259,880,083 | 259,619,211 | 2,598.80 | 2,596.19 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 265,125 | 12,590 | 265,125 | 12,590 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 8,038,255,319 | 7,987,510,316 | 80,382.55 | 79,875.10 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 32,803,073 | 32,539,240 | 1,025,096.03 | 1,016,851.25 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 608,281 | 352,510 | 608,281 | 352,510 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 2,080,192 | 1,824,464 | 2,080,192 | 1,824,464 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 541,373 | 288,825 | 541,373 | 288,825 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 825,507 | 573,083 | 825,507 | 573,083 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 803,890 | 551,456 | 803,890 | 551,456 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 763,615,182 | 763,354,126 | 7,636.15 | 7,633.54 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 859,357,575 | 859,097,012 | 8,593.58 | 8,590.97 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 633,878 | 381,444 | 633,878 | 381,444 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 260,499 | 7,964 | 260,499 | 7,964 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 801,048 | 548,297 | 25,032.75 | 17,134.28 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 444,114 | 191,363 | 444,114 | 191,363 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 439,150 | 186,383 | 439,150 | 186,383 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,372,549 | 2,115,756 | 74,142.16 | 66,117.38 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 639,908 | 383,939 | 639,908 | 383,939 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 943,520 | 689,933 | 29,485 | 21,560.41 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 444,209 | 191,458 | 444,209 | 191,458 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 443,138 | 190,371 | 443,138 | 190,371 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 606,572 | 353,814 | 6,065.72 | 3,538.14 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 605,174 | 352,416 | 6,051.74 | 3,524.16 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,863,997 | 2,607,684 | 89,499.91 | 81,490.12 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 727,385 | 471,052 | 727,385 | 471,052 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 346,064 | 93,346 | 346,064 | 93,346 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 450,788 | 198,021 | 450,788 | 198,021 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 504,783 | 252,016 | 15,774.47 | 7,875.50 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 595,782 | 342,188 | 5,957.82 | 3,421.88 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 606,633 | 353,875 | 6,066.33 | 3,538.75 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 594,407 | 340,813 | 5,944.07 | 3,408.13 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 605,148 | 352,390 | 6,051.48 | 3,523.90 |
| node-store | stable | 100 | len | 1 / call | 1 | 346,073 | 93,355 | 346,073 | 93,355 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 6,492,953 | 6,236,289 | 64,929.53 | 62,362.89 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 4,674,938 | 4,418,978 | 146,091.81 | 138,093.06 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 467,788 | 211,828 | 467,788 | 211,828 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 961,463 | 705,494 | 961,463 | 705,494 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 449,889 | 197,122 | 449,889 | 197,122 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 643,678 | 390,786 | 643,678 | 390,786 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 626,731 | 373,957 | 626,731 | 373,957 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 781,859 | 528,265 | 7,818.59 | 5,282.65 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 838,569 | 584,975 | 8,385.69 | 5,849.75 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 631,622 | 378,848 | 631,622 | 378,848 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 341,342 | 88,609 | 341,342 | 88,609 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 3,010,813 | 2,754,017 | 94,087.91 | 86,063.03 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 617,625 | 364,610 | 617,625 | 364,610 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 691,603 | 438,602 | 691,603 | 438,602 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 6,752,827 | 6,491,639 | 211,025.84 | 202,863.72 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 898,024 | 641,810 | 898,024 | 641,810 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 3,430,017 | 3,171,965 | 107,188.03 | 99,123.91 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 617,725 | 364,710 | 617,725 | 364,710 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 695,206 | 442,205 | 695,206 | 442,205 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 26,152,032 | 25,890,732 | 2,615.20 | 2,589.07 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 26,051,489 | 25,790,217 | 2,605.15 | 2,579.02 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 3,633,613 | 3,377,290 | 113,550.41 | 105,540.31 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 1,414,855 | 1,158,294 | 1,414,855 | 1,158,294 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 346,235 | 93,472 | 346,235 | 93,472 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 628,668 | 375,667 | 628,668 | 375,667 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 751,693 | 498,692 | 23,490.41 | 15,584.12 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 30,274,043 | 30,013,036 | 3,027.40 | 3,001.30 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 26,152,093 | 25,890,793 | 2,615.21 | 2,589.08 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 30,173,525 | 29,912,546 | 3,017.35 | 2,991.25 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 26,051,463 | 25,790,191 | 2,605.15 | 2,579.02 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 346,244 | 93,481 | 346,244 | 93,481 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 798,949,812 | 793,765,583 | 79,894.98 | 79,376.56 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 18,197,923 | 17,934,188 | 568,685.09 | 560,443.38 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 671,137 | 414,939 | 671,137 | 414,939 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,796,273 | 1,540,059 | 1,796,273 | 1,540,059 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 627,549 | 374,548 | 627,549 | 374,548 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 817,936 | 565,055 | 817,936 | 565,055 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 884,583 | 631,820 | 884,583 | 631,820 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 77,993,198 | 77,732,338 | 7,799.32 | 7,773.23 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 87,884,773 | 87,623,960 | 8,788.48 | 8,762.40 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 797,573 | 544,810 | 797,573 | 544,810 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 341,621 | 88,744 | 341,621 | 88,744 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 5,733,404 | 5,475,410 | 179,168.88 | 171,106.56 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 696,786 | 443,781 | 696,786 | 443,781 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 689,677 | 436,668 | 689,677 | 436,668 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 14,065,073 | 13,801,243 | 439,533.53 | 431,288.84 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 1,057,676 | 801,468 | 1,057,676 | 801,468 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 7,855,398 | 7,594,501 | 245,481.19 | 237,328.16 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 696,881 | 443,876 | 696,881 | 443,876 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 774,033 | 521,024 | 774,033 | 521,024 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 265,056,946 | 264,795,631 | 2,650.57 | 2,647.96 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 264,056,761 | 263,795,433 | 2,640.57 | 2,637.95 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,807,836 | 3,551,499 | 118,994.88 | 110,984.34 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 1,578,049 | 1,321,474 | 1,578,049 | 1,321,474 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 346,252 | 93,371 | 346,252 | 93,371 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 708,794 | 455,785 | 708,794 | 455,785 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 833,896 | 580,887 | 26,059.25 | 18,152.72 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 303,321,963 | 303,060,674 | 3,033.22 | 3,030.61 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 265,057,007 | 264,795,692 | 2,650.57 | 2,647.96 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 302,321,586 | 302,060,284 | 3,023.22 | 3,020.60 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 264,056,735 | 263,795,407 | 2,640.57 | 2,637.95 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 346,261 | 93,380 | 346,261 | 93,380 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 8,404,101,096 | 8,353,273,511 | 84,041.01 | 83,532.74 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 33,209,690 | 32,945,420 | 1,037,802.81 | 1,029,544.38 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 775,108 | 518,904 | 775,108 | 518,904 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 2,331,291 | 2,075,083 | 2,331,291 | 2,075,083 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 707,976 | 454,967 | 707,976 | 454,967 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 994,595 | 741,714 | 994,595 | 741,714 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 977,741 | 724,732 | 977,741 | 724,732 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 781,984,686 | 781,723,402 | 7,819.85 | 7,817.23 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 890,556,063 | 890,295,187 | 8,905.56 | 8,902.95 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 803,621 | 550,612 | 803,621 | 550,612 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 341,635 | 88,754 | 341,635 | 88,754 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 2,052,587 | 1,796,100 | 64,143.34 | 56,128.12 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 651,923 | 396,356 | 651,923 | 396,356 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 458,362 | 202,795 | 458,362 | 202,795 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 264,348 | 12,050 | 264,348 | 12,050 |
| rtree | retained | 100 | len | 1 / call | 1 | 264,354 | 12,056 | 264,354 | 12,056 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 4,104,894 | 3,848,747 | 41,048.94 | 38,487.47 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,873,756 | 1,617,280 | 58,554.88 | 50,540 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 456,930 | 201,363 | 456,930 | 201,363 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 456,930 | 201,363 | 456,930 | 201,363 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 270,642 | 15,075 | 270,642 | 15,075 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 270,396 | 14,829 | 270,396 | 14,829 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 457,165 | 201,598 | 457,165 | 201,598 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 283,501 | 31,203 | 283,501 | 31,203 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 270,909 | 18,611 | 270,909 | 18,611 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 550,006 | 296,872 | 5,500.06 | 2,968.72 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 501,316 | 248,182 | 5,013.16 | 2,481.82 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 489,632 | 236,498 | 4,896.32 | 2,364.98 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 1,058,732 | 805,598 | 10,587.32 | 8,055.98 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 476,526 | 223,268 | 4,765.26 | 2,232.68 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 288,130 | 35,832 | 288,130 | 35,832 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 269,621 | 17,323 | 269,621 | 17,323 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 338,476 | 86,048 | 338,476 | 86,048 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,818,330 | 3,561,968 | 119,322.81 | 111,311.50 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,220,344 | 964,777 | 1,220,344 | 964,777 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,055,344 | 799,777 | 1,055,344 | 799,777 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 264,468 | 12,170 | 264,468 | 12,170 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 264,474 | 12,176 | 264,474 | 12,176 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 937,388,085 | 932,143,534 | 93,738.81 | 93,214.35 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 8,135,592 | 7,873,585 | 254,237.25 | 246,049.53 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 973,086 | 717,519 | 973,086 | 717,519 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 973,086 | 717,519 | 973,086 | 717,519 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 350,651 | 95,084 | 350,651 | 95,084 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 350,405 | 94,838 | 350,405 | 94,838 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 972,966 | 717,399 | 972,966 | 717,399 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 944,555 | 691,425 | 944,555 | 691,425 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 351,369 | 99,075 | 351,369 | 99,075 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 54,004,106 | 53,744,820 | 5,400.41 | 5,374.48 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 47,336,784 | 47,077,870 | 4,733.68 | 4,707.79 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 47,563,500 | 47,303,700 | 4,756.35 | 4,730.37 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 100,329,155 | 100,069,869 | 10,032.92 | 10,006.99 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 45,190,582 | 44,930,234 | 4,519.06 | 4,493.02 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 958,989 | 705,859 | 958,989 | 705,859 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 349,856 | 97,562 | 349,856 | 97,562 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 1,062,937 | 809,542 | 1,062,937 | 809,542 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 4,703,897 | 4,447,639 | 146,996.78 | 138,988.72 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,854,211 | 1,598,644 | 1,854,211 | 1,598,644 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,396,194 | 1,140,627 | 1,396,194 | 1,140,627 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 264,468 | 12,170 | 264,468 | 12,170 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 264,474 | 12,176 | 264,474 | 12,176 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 14,851,649,326 | 14,800,254,520 | 148,516.49 | 148,002.55 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 26,969,809 | 26,707,451 | 842,806.53 | 834,607.84 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 3,162,586 | 2,905,907 | 3,162,586 | 2,905,907 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 3,162,586 | 2,905,907 | 3,162,586 | 2,905,907 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 350,829 | 95,262 | 350,829 | 95,262 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 350,804 | 95,237 | 350,804 | 95,237 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 3,161,646 | 2,905,112 | 3,161,646 | 2,905,112 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 1,028,343 | 775,099 | 1,028,343 | 775,099 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 351,492 | 99,198 | 351,492 | 99,198 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 525,379,962 | 525,120,992 | 5,253.80 | 5,251.21 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 458,012,714 | 457,753,320 | 4,580.13 | 4,577.53 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 458,973,985 | 458,714,990 | 4,589.74 | 4,587.15 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 961,440,884 | 961,181,914 | 9,614.41 | 9,611.82 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 437,017,109 | 436,757,520 | 4,370.17 | 4,367.58 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,427,598 | 2,174,124 | 2,427,598 | 2,174,124 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 350,003 | 97,709 | 350,003 | 97,709 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 1,325,664 | 1,072,548 | 1,325,664 | 1,072,548 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 2,311,060 | 2,054,141 | 72,220.62 | 64,191.91 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 893,518 | 637,508 | 893,518 | 637,508 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 621,783 | 365,773 | 621,783 | 365,773 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 345,402 | 92,775 | 345,402 | 92,775 |
| rtree | stable | 100 | len | 1 / call | 1 | 345,408 | 92,781 | 345,408 | 92,781 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,411,634 | 4,155,050 | 44,116.34 | 41,550.50 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 2,163,536 | 1,906,617 | 67,610.50 | 59,581.78 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 621,011 | 365,017 | 621,011 | 365,017 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 621,011 | 365,017 | 621,011 | 365,017 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 433,621 | 177,611 | 433,621 | 177,611 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 433,594 | 177,600 | 433,594 | 177,600 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 621,069 | 365,059 | 621,069 | 365,059 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 447,663 | 194,891 | 447,663 | 194,891 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 434,379 | 181,607 | 434,379 | 181,607 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 726,263 | 472,655 | 7,262.63 | 4,726.55 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 679,050 | 425,442 | 6,790.50 | 4,254.42 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 665,624 | 412,016 | 6,656.24 | 4,120.16 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,277,864 | 1,024,256 | 12,778.64 | 10,242.56 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 652,889 | 399,157 | 6,528.89 | 3,991.57 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 452,808 | 200,036 | 452,808 | 200,036 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 433,097 | 180,325 | 433,097 | 180,325 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 507,791 | 255,164 | 507,791 | 255,164 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 4,297,536 | 4,040,811 | 134,298 | 126,275.34 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,384,451 | 1,128,441 | 1,384,451 | 1,128,441 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,379,719 | 1,123,709 | 1,379,719 | 1,123,709 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 345,522 | 92,895 | 345,522 | 92,895 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 345,528 | 92,901 | 345,528 | 92,901 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 954,702,083 | 949,449,150 | 95,470.21 | 94,944.91 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 8,663,371 | 8,400,787 | 270,730.34 | 262,524.59 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 1,298,199 | 1,042,184 | 1,298,199 | 1,042,184 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 1,298,199 | 1,042,184 | 1,298,199 | 1,042,184 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 513,855 | 257,845 | 513,855 | 257,845 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 513,634 | 257,619 | 513,634 | 257,619 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 1,298,196 | 1,042,186 | 1,298,196 | 1,042,186 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 1,196,146 | 942,807 | 1,196,146 | 942,807 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 514,541 | 261,790 | 514,541 | 261,790 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 55,637,867 | 55,378,372 | 5,563.79 | 5,537.84 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 49,101,799 | 48,842,705 | 4,910.18 | 4,884.27 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 49,197,261 | 48,937,252 | 4,919.73 | 4,893.73 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 106,113,169 | 105,853,674 | 10,611.32 | 10,585.37 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 46,839,917 | 46,579,379 | 4,683.99 | 4,657.94 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 1,291,586 | 1,038,247 | 1,291,586 | 1,038,247 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 513,019 | 260,268 | 513,019 | 260,268 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 1,316,964 | 1,063,123 | 1,316,964 | 1,063,123 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 5,169,758 | 4,913,033 | 161,554.94 | 153,532.28 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 2,095,909 | 1,839,899 | 2,095,909 | 1,839,899 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,560,374 | 1,304,364 | 1,560,374 | 1,304,364 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 345,522 | 92,895 | 345,522 | 92,895 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 345,528 | 92,901 | 345,528 | 92,901 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 15,004,045,245 | 14,952,545,448 | 150,040.45 | 149,525.45 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 28,206,622 | 27,943,750 | 881,456.94 | 873,242.19 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 3,416,771 | 3,159,536 | 3,416,771 | 3,159,536 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 3,416,771 | 3,159,536 | 3,416,771 | 3,159,536 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 514,033 | 258,023 | 514,033 | 258,023 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 514,033 | 258,018 | 514,033 | 258,018 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 3,416,491 | 3,159,395 | 3,416,491 | 3,159,395 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 1,199,076 | 945,633 | 1,199,076 | 945,633 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 514,664 | 261,913 | 514,664 | 261,913 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 538,956,763 | 538,697,603 | 5,389.57 | 5,386.98 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 472,882,747 | 472,623,144 | 4,728.83 | 4,726.23 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 472,550,784 | 472,291,601 | 4,725.51 | 4,722.92 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 1,016,540,838 | 1,016,281,678 | 10,165.41 | 10,162.82 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 450,757,404 | 450,497,606 | 4,507.57 | 4,504.98 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 2,691,751 | 2,438,068 | 2,691,751 | 2,438,068 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 513,166 | 260,415 | 513,166 | 260,415 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 1,420,047 | 1,166,474 | 1,420,047 | 1,166,474 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 282,263 | 29,965 | 282,263 | 29,965 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 351,841 | 99,543 | 3,518.41 | 995.43 |
| set | retained | 100 | any-first | 1 / keys | 1 | 282,245 | 29,947 | 282,245 | 29,947 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 351,821 | 99,523 | 3,518.21 | 995.23 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 8,457,826 | 8,202,381 | 84,578.26 | 82,023.81 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 3,648,204 | 3,392,759 | 114,006.38 | 106,023.72 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 262,609 | 7,164 | 262,609 | 7,164 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 505,540 | 253,242 | 15,798.12 | 7,913.81 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 585,439 | 333,141 | 18,294.97 | 10,410.66 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 5,960,325 | 5,702,015 | 59,603.25 | 57,020.15 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,783,107 | 5,526,702 | 57,831.07 | 55,267.02 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 3,173,970 | 2,915,567 | 31,739.70 | 29,155.67 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,713,803 | 3,457,543 | 37,138.03 | 34,575.43 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,694,579 | 1,439,279 | 52,955.59 | 44,977.47 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 2,104,240 | 1,848,940 | 65,757.50 | 57,779.38 |
| set | retained | 100 | find-first | 1 / keys | 1 | 282,211 | 29,913 | 282,211 | 29,913 |
| set | retained | 100 | find-last | 100 / keys | 1 | 351,503 | 99,205 | 3,515.03 | 992.05 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 351,590 | 99,292 | 3,515.90 | 992.92 |
| set | retained | 100 | first | 1 / call | 1 | 282,612 | 30,314 | 282,612 | 30,314 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 350,825 | 98,527 | 3,508.25 | 985.27 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 351,516 | 99,218 | 3,515.16 | 992.18 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 5,486,642 | 5,229,298 | 54,866.42 | 52,292.98 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 504,541 | 252,243 | 15,766.91 | 7,882.59 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 584,184 | 331,886 | 18,255.75 | 10,371.44 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,676,621 | 1,421,207 | 52,394.41 | 44,412.72 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 2,087,381 | 1,831,967 | 65,230.66 | 57,248.97 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 467,925 | 212,480 | 467,925 | 212,480 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 3,244,656 | 2,986,232 | 32,446.56 | 29,862.32 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,761,244 | 3,504,984 | 37,612.44 | 35,049.84 |
| set | retained | 100 | is-empty | 1 / call | 1 | 264,344 | 12,046 | 264,344 | 12,046 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 297,156 | 44,858 | 11,886.24 | 1,794.32 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 352,703 | 100,405 | 3,527.03 | 1,004.05 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 299,912 | 47,614 | 9,372.25 | 1,487.94 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 306,904 | 54,606 | 9,590.75 | 1,706.44 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 358,329 | 106,031 | 3,583.29 | 1,060.31 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 302,906 | 50,608 | 9,465.81 | 1,581.50 |
| set | retained | 100 | last | 1 / call | 1 | 287,110 | 34,812 | 287,110 | 34,812 |
| set | retained | 100 | len | 1 / call | 1 | 264,353 | 12,055 | 264,353 | 12,055 |
| set | retained | 100 | new-empty | 1 / call | 1 | 592,425 | 335,095 | 592,425 | 335,095 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 3,629,167 | 3,373,722 | 113,411.47 | 105,428.81 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 3,648,516 | 3,393,071 | 114,016.12 | 106,033.47 |
| set | retained | 100 | populate | 100 / entry | 1 | 5,119,432 | 4,864,183 | 51,194.32 | 48,641.83 |
| set | retained | 100 | range-empty | 1 / call | 1 | 282,648 | 30,350 | 282,648 | 30,350 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 316,306 | 64,008 | 9,884.56 | 2,000.25 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 321,079 | 68,781 | 10,033.72 | 2,149.41 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 315,881 | 63,583 | 9,871.28 | 1,986.97 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 321,313 | 69,015 | 10,041.03 | 2,156.72 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 259,597 | 7,299 | 259,597 | 7,299 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 1,002,415 | 747,001 | 31,325.47 | 23,343.78 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 3,668,677 | 3,413,263 | 114,646.16 | 106,664.47 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 5,559,392 | 5,303,947 | 55,593.92 | 53,039.47 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 1,001,849 | 746,435 | 31,307.78 | 23,326.09 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 3,672,079 | 3,416,665 | 114,752.47 | 106,770.78 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,694,415 | 1,439,115 | 52,950.47 | 44,972.34 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 2,104,527 | 1,849,227 | 65,766.47 | 57,788.34 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 428,778 | 176,480 | 4,287.78 | 1,764.80 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 299,109 | 46,811 | 9,347.16 | 1,462.84 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 301,514 | 49,216 | 9,422.31 | 1,538 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 9,135,066 | 8,876,108 | 91,350.66 | 88,761.08 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 11,237,705 | 10,725,071 | 56,188.53 | 53,625.36 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 286,381 | 34,083 | 286,381 | 34,083 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 11,348,200 | 11,089,117 | 1,134.82 | 1,108.91 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 286,363 | 34,065 | 286,363 | 34,065 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 11,348,180 | 11,089,097 | 1,134.82 | 1,108.91 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 1,615,836,593 | 1,613,282,154 | 161,583.66 | 161,328.22 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 6,324,946 | 6,069,501 | 197,654.56 | 189,671.91 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 262,729 | 7,284 | 262,729 | 7,284 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 665,242 | 413,062 | 20,788.81 | 12,908.19 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 932,503 | 680,323 | 29,140.72 | 21,260.09 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 806,508,027 | 806,243,038 | 80,650.80 | 80,624.30 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 731,352,324 | 728,722,787 | 73,135.23 | 72,872.28 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 407,596,922 | 407,330,689 | 40,759.69 | 40,733.07 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 555,563,047 | 552,934,955 | 55,556.30 | 55,293.50 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,969,109 | 1,713,664 | 61,534.66 | 53,552 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,747,062 | 2,491,617 | 85,845.69 | 77,863.03 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 286,329 | 34,031 | 286,329 | 34,031 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 11,328,062 | 11,068,979 | 1,132.81 | 1,106.90 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 11,328,149 | 11,069,066 | 1,132.81 | 1,106.91 |
| set | retained | 10,000 | first | 1 / call | 1 | 286,730 | 34,432 | 286,730 | 34,432 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 11,317,364 | 11,058,281 | 1,131.74 | 1,105.83 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 11,377,455 | 11,118,372 | 1,137.75 | 1,111.84 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 777,687,646 | 777,422,387 | 77,768.76 | 77,742.24 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 664,371 | 412,191 | 20,761.59 | 12,880.97 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 931,376 | 679,196 | 29,105.50 | 21,224.88 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,972,688 | 1,717,388 | 61,646.50 | 53,668.38 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,739,558 | 2,484,258 | 85,611.19 | 77,633.06 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 644,162 | 388,717 | 644,162 | 388,717 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 406,666,901 | 406,402,031 | 40,666.69 | 40,640.20 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 554,574,122 | 551,965,427 | 55,457.41 | 55,196.54 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 264,464 | 12,166 | 264,464 | 12,166 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 480,680 | 228,382 | 15,021.25 | 7,136.94 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 11,438,042 | 11,178,959 | 1,143.80 | 1,117.90 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 384,916 | 132,618 | 12,028.62 | 4,144.31 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 590,654 | 338,356 | 18,457.94 | 10,573.62 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 11,790,449 | 11,531,740 | 1,179.04 | 1,153.17 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 580,756 | 328,458 | 18,148.62 | 10,264.31 |
| set | retained | 10,000 | last | 1 / call | 1 | 481,544 | 229,246 | 481,544 | 229,246 |
| set | retained | 10,000 | len | 1 / call | 1 | 264,473 | 12,175 | 264,473 | 12,175 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 592,425 | 335,095 | 592,425 | 335,095 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 6,388,500 | 6,133,055 | 199,640.62 | 191,657.97 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 6,712,800 | 6,457,355 | 209,775 | 201,792.34 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 670,923,644 | 665,694,040 | 67,092.36 | 66,569.40 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 452,110 | 199,812 | 452,110 | 199,812 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 560,902 | 308,604 | 17,528.19 | 9,643.88 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 586,681 | 334,415 | 18,333.78 | 10,450.47 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 560,057 | 307,791 | 17,501.78 | 9,618.47 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 585,971 | 333,705 | 18,311.59 | 10,428.28 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 259,597 | 7,299 | 259,597 | 7,299 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 2,275,357 | 2,020,057 | 71,104.91 | 63,126.78 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 6,270,129 | 6,014,829 | 195,941.53 | 187,963.41 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 1,061,014,353 | 1,058,438,305 | 106,101.44 | 105,843.83 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 2,274,823 | 2,019,523 | 71,088.22 | 63,110.09 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 6,273,563 | 6,018,263 | 196,048.84 | 188,070.72 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,009,160 | 1,753,715 | 62,786.25 | 54,803.59 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,765,945 | 2,510,500 | 86,435.78 | 78,453.12 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 19,067,817 | 18,808,734 | 1,906.78 | 1,880.87 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 384,113 | 131,815 | 12,003.53 | 4,119.22 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 579,585 | 327,287 | 18,112.03 | 10,227.72 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 1,266,108,555 | 1,265,842,904 | 126,610.86 | 126,584.29 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,431,170,979 | 1,425,906,409 | 71,558.55 | 71,295.32 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 373,605 | 121,307 | 373,605 | 121,307 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 104,774,329 | 104,515,632 | 1,047.74 | 1,045.16 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 373,587 | 121,289 | 373,587 | 121,289 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 104,774,309 | 104,515,612 | 1,047.74 | 1,045.16 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 20,705,265,486 | 20,680,231,887 | 207,052.65 | 206,802.32 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 7,324,341 | 7,068,896 | 228,885.66 | 220,903 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 262,729 | 7,284 | 262,729 | 7,284 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 857,547 | 605,367 | 26,798.34 | 18,917.72 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,162,374 | 910,194 | 36,324.19 | 28,443.56 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 8,857,219,879 | 8,856,955,012 | 88,572.20 | 88,569.55 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 7,876,640,777 | 7,850,845,614 | 78,766.41 | 78,508.46 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 4,489,902,979 | 4,489,637,160 | 44,899.03 | 44,896.37 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 6,025,195,400 | 5,999,428,487 | 60,251.95 | 59,994.28 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,363,821 | 2,108,376 | 73,869.41 | 65,886.75 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 3,176,248 | 2,920,803 | 99,257.75 | 91,275.09 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 373,553 | 121,255 | 373,553 | 121,255 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 104,574,191 | 104,315,494 | 1,045.74 | 1,043.15 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 104,574,278 | 104,315,581 | 1,045.74 | 1,043.16 |
| set | retained | 100,000 | first | 1 / call | 1 | 373,954 | 121,656 | 373,954 | 121,656 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 104,473,493 | 104,214,796 | 1,044.73 | 1,042.15 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 105,073,584 | 104,814,887 | 1,050.74 | 1,048.15 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 8,758,129,170 | 8,757,863,687 | 87,581.29 | 87,578.64 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 856,804 | 604,624 | 26,775.12 | 18,894.50 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 1,161,375 | 909,195 | 36,292.97 | 28,412.34 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,368,990 | 2,113,690 | 74,030.94 | 66,052.81 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 3,169,746 | 2,914,446 | 99,054.56 | 91,076.44 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 809,237 | 553,792 | 809,237 | 553,792 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 4,442,577,041 | 4,442,311,730 | 44,425.77 | 44,423.12 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 5,968,157,944 | 5,942,615,181 | 59,681.58 | 59,426.15 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 264,464 | 12,166 | 264,464 | 12,166 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 803,174 | 550,876 | 25,099.19 | 17,214.88 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 105,674,171 | 105,415,474 | 1,056.74 | 1,054.15 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 473,146 | 220,848 | 14,785.81 | 6,901.50 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 749,906 | 497,608 | 23,434.56 | 15,550.25 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 112,615,593 | 112,356,447 | 1,126.16 | 1,123.56 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 759,458 | 507,160 | 23,733.06 | 15,848.75 |
| set | retained | 100,000 | last | 1 / call | 1 | 656,669 | 404,371 | 656,669 | 404,371 |
| set | retained | 100,000 | len | 1 / call | 1 | 264,473 | 12,175 | 264,473 | 12,175 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 592,425 | 335,095 | 592,425 | 335,095 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 7,242,385 | 6,986,940 | 226,324.53 | 218,341.88 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 8,714,130 | 8,458,685 | 272,316.56 | 264,333.91 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 8,687,611,263 | 8,636,227,306 | 86,876.11 | 86,362.27 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 617,100 | 364,802 | 617,100 | 364,802 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 810,554 | 558,256 | 25,329.81 | 17,445.50 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 844,746 | 592,465 | 26,398.31 | 18,514.53 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 809,775 | 557,494 | 25,305.47 | 17,421.69 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 844,340 | 592,059 | 26,385.62 | 18,501.84 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 259,597 | 7,299 | 259,597 | 7,299 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 2,817,519 | 2,562,219 | 88,047.47 | 80,069.34 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 7,173,917 | 6,918,617 | 224,184.91 | 216,206.78 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 13,234,736,058 | 13,209,506,439 | 132,347.36 | 132,095.06 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 2,817,017 | 2,561,717 | 88,031.78 | 80,053.66 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 7,177,383 | 6,922,083 | 224,293.22 | 216,315.09 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,407,264 | 2,151,819 | 75,227 | 67,244.34 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 3,195,300 | 2,939,855 | 99,853.12 | 91,870.47 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 181,973,946 | 181,715,249 | 1,819.74 | 1,817.15 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 472,343 | 220,045 | 14,760.72 | 6,876.41 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 758,287 | 505,989 | 23,696.47 | 15,812.16 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 13,467,415,503 | 13,467,149,131 | 134,674.16 | 134,671.49 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 14,878,723,875 | 14,827,101,044 | 74,393.62 | 74,135.51 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 447,135 | 194,363 | 447,135 | 194,363 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 519,601 | 266,829 | 5,196.01 | 2,668.29 |
| set | stable | 100 | any-first | 1 / keys | 1 | 447,117 | 194,345 | 447,117 | 194,345 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 519,581 | 266,809 | 5,195.81 | 2,668.09 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 8,926,604 | 8,670,743 | 89,266.04 | 86,707.43 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 3,991,214 | 3,735,353 | 124,725.44 | 116,729.78 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 343,663 | 87,889 | 343,663 | 87,889 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 736,601 | 483,829 | 23,018.78 | 15,119.66 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 816,662 | 563,890 | 25,520.69 | 17,621.56 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 6,529,804 | 6,271,040 | 65,298.04 | 62,710.40 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 6,359,447 | 6,102,593 | 63,594.47 | 61,025.93 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 3,679,016 | 3,420,415 | 36,790.16 | 34,204.15 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,377,004 | 4,120,171 | 43,770.04 | 41,201.71 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,920,402 | 1,664,639 | 60,012.56 | 52,019.97 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,390,004 | 2,134,241 | 74,687.62 | 66,695.03 |
| set | stable | 100 | find-first | 1 / keys | 1 | 447,083 | 194,311 | 447,083 | 194,311 |
| set | stable | 100 | find-last | 100 / keys | 1 | 519,263 | 266,491 | 5,192.63 | 2,664.91 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 519,350 | 266,578 | 5,193.50 | 2,665.78 |
| set | stable | 100 | first | 1 / call | 1 | 447,484 | 194,712 | 447,484 | 194,712 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 518,585 | 265,813 | 5,185.85 | 2,658.13 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 519,276 | 266,504 | 5,192.76 | 2,665.04 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 6,087,835 | 5,830,045 | 60,878.35 | 58,300.45 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 735,602 | 482,830 | 22,987.56 | 15,088.44 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 815,407 | 562,635 | 25,481.47 | 17,582.34 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,902,238 | 1,646,361 | 59,444.94 | 51,448.78 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,373,728 | 2,117,851 | 74,179 | 66,182.84 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 632,082 | 376,221 | 632,082 | 376,221 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 3,788,818 | 3,530,207 | 37,888.18 | 35,302.07 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 4,395,739 | 4,138,906 | 43,957.39 | 41,389.06 |
| set | stable | 100 | is-empty | 1 / call | 1 | 345,398 | 92,771 | 345,398 | 92,771 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 462,657 | 209,885 | 18,506.28 | 8,395.40 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 520,463 | 267,691 | 5,204.63 | 2,676.91 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 465,413 | 212,641 | 14,544.16 | 6,645.03 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 472,405 | 219,633 | 14,762.66 | 6,863.53 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 525,283 | 272,511 | 5,252.83 | 2,725.11 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 468,407 | 215,635 | 14,637.72 | 6,738.59 |
| set | stable | 100 | last | 1 / call | 1 | 451,982 | 199,210 | 451,982 | 199,210 |
| set | stable | 100 | len | 1 / call | 1 | 345,407 | 92,780 | 345,407 | 92,780 |
| set | stable | 100 | new-empty | 1 / call | 1 | 905,416 | 647,757 | 905,416 | 647,757 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 3,994,861 | 3,738,989 | 124,839.41 | 116,843.41 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 4,015,677 | 3,759,805 | 125,489.91 | 117,493.91 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,548,418 | 5,292,716 | 55,484.18 | 52,927.16 |
| set | stable | 100 | range-empty | 1 / call | 1 | 447,520 | 194,748 | 447,520 | 194,748 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 482,436 | 229,664 | 15,076.12 | 7,177 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 487,209 | 234,437 | 15,225.28 | 7,326.16 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 481,980 | 229,208 | 15,061.88 | 7,162.75 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 487,423 | 234,651 | 15,231.97 | 7,332.84 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 340,651 | 88,024 | 340,651 | 88,024 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,217,666 | 961,789 | 38,052.06 | 30,055.91 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 4,008,881 | 3,753,004 | 125,277.53 | 117,281.38 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 5,996,076 | 5,740,215 | 59,960.76 | 57,402.15 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,217,100 | 961,223 | 38,034.38 | 30,038.22 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 4,012,283 | 3,756,406 | 125,383.84 | 117,387.69 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,920,238 | 1,664,475 | 60,007.44 | 52,014.84 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,390,291 | 2,134,528 | 74,696.59 | 66,704 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 596,538 | 343,766 | 5,965.38 | 3,437.66 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 464,610 | 211,838 | 14,519.06 | 6,619.94 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 467,015 | 214,243 | 14,594.22 | 6,695.09 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 9,838,565 | 9,579,420 | 98,385.65 | 95,794.20 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 12,348,506 | 11,834,933 | 61,742.53 | 59,174.67 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 532,090 | 279,318 | 532,090 | 279,318 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 11,868,072 | 11,608,515 | 1,186.81 | 1,160.85 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 532,072 | 279,300 | 532,072 | 279,300 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 11,868,052 | 11,608,495 | 1,186.81 | 1,160.85 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 1,661,048,311 | 1,658,489,701 | 166,104.83 | 165,848.97 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 6,877,229 | 6,621,368 | 214,913.41 | 206,917.75 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 343,783 | 88,009 | 343,783 | 88,009 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 1,007,800 | 755,163 | 31,493.75 | 23,598.84 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,275,223 | 1,022,586 | 39,850.72 | 31,955.81 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 839,320,760 | 839,055,503 | 83,932.08 | 83,905.55 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 766,040,289 | 763,405,570 | 76,604.03 | 76,340.56 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 422,588,022 | 422,321,737 | 42,258.80 | 42,232.17 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 614,454,498 | 611,821,096 | 61,445.45 | 61,182.11 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,303,939 | 2,048,046 | 71,998.09 | 64,001.44 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 3,135,042 | 2,879,149 | 97,970.06 | 89,973.41 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 532,038 | 279,266 | 532,038 | 279,266 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 11,847,934 | 11,588,377 | 1,184.79 | 1,158.84 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 11,848,021 | 11,588,464 | 1,184.80 | 1,158.85 |
| set | stable | 10,000 | first | 1 / call | 1 | 532,439 | 279,667 | 532,439 | 279,667 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 11,837,236 | 11,577,679 | 1,183.72 | 1,157.77 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 11,897,327 | 11,637,770 | 1,189.73 | 1,163.78 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 820,889,040 | 820,622,952 | 82,088.90 | 82,062.30 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 1,006,929 | 754,292 | 31,466.53 | 23,571.62 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,274,096 | 1,021,459 | 39,815.50 | 31,920.59 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,316,762 | 2,061,015 | 72,398.81 | 64,406.72 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 3,147,548 | 2,891,801 | 98,360.88 | 90,368.78 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 889,184 | 633,323 | 889,184 | 633,323 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 425,935,536 | 425,670,489 | 42,593.55 | 42,567.05 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 612,677,968 | 610,064,355 | 61,267.80 | 61,006.44 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 345,518 | 92,891 | 345,518 | 92,891 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 727,616 | 474,844 | 22,738 | 14,838.88 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 11,957,914 | 11,698,357 | 1,195.79 | 1,169.84 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 631,254 | 378,482 | 19,726.69 | 11,827.56 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 838,314 | 585,542 | 26,197.31 | 18,298.19 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 12,328,970 | 12,069,787 | 1,232.90 | 1,206.98 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 827,012 | 574,240 | 25,844.12 | 17,945 |
| set | stable | 10,000 | last | 1 / call | 1 | 727,171 | 474,399 | 727,171 | 474,399 |
| set | stable | 10,000 | len | 1 / call | 1 | 345,527 | 92,900 | 345,527 | 92,900 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 905,637 | 647,877 | 905,637 | 647,877 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 6,940,037 | 6,684,165 | 216,876.16 | 208,880.16 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 7,230,993 | 6,975,121 | 225,968.53 | 217,972.53 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 704,016,654 | 698,779,515 | 70,401.67 | 69,877.95 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 697,819 | 445,047 | 697,819 | 445,047 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 807,838 | 555,066 | 25,244.94 | 17,345.81 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 833,350 | 580,627 | 26,042.19 | 18,144.59 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 806,726 | 554,003 | 25,210.19 | 17,312.59 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 832,640 | 579,917 | 26,020 | 18,122.41 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 340,651 | 88,024 | 340,651 | 88,024 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 2,601,582 | 2,345,835 | 81,299.44 | 73,307.34 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 6,841,404 | 6,585,657 | 213,793.88 | 205,801.78 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 1,100,875,070 | 1,098,294,934 | 110,087.51 | 109,829.49 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 2,601,048 | 2,345,301 | 81,282.75 | 73,290.66 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 6,844,838 | 6,589,091 | 213,901.19 | 205,909.09 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,332,140 | 2,076,279 | 72,879.38 | 64,883.72 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 3,161,233 | 2,905,372 | 98,788.53 | 90,792.88 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 19,587,689 | 19,328,132 | 1,958.77 | 1,932.81 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 630,451 | 377,679 | 19,701.59 | 11,802.47 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 825,841 | 573,069 | 25,807.53 | 17,908.41 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 1,308,481,403 | 1,308,215,276 | 130,848.14 | 130,821.53 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,507,110,515 | 1,501,835,440 | 75,355.53 | 75,091.77 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 620,151 | 367,379 | 620,151 | 367,379 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 107,811,535 | 107,552,364 | 1,078.12 | 1,075.52 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 620,133 | 367,361 | 620,133 | 367,361 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 107,811,515 | 107,552,344 | 1,078.12 | 1,075.52 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 21,294,460,931 | 21,269,386,553 | 212,944.61 | 212,693.87 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 7,924,568 | 7,668,707 | 247,642.75 | 239,647.09 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 343,783 | 88,009 | 343,783 | 88,009 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,231,911 | 979,274 | 38,497.22 | 30,602.31 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,456,900 | 1,204,263 | 45,528.12 | 37,633.22 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 9,254,440,254 | 9,254,174,673 | 92,544.40 | 92,541.75 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 8,300,399,745 | 8,274,552,503 | 83,004.00 | 82,745.53 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 4,690,170,963 | 4,689,904,870 | 46,901.71 | 46,899.05 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 6,655,459,819 | 6,629,638,600 | 66,554.60 | 66,296.39 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,733,849 | 2,477,956 | 85,432.78 | 77,436.12 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 3,516,702 | 3,260,809 | 109,896.94 | 101,900.28 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 620,099 | 367,327 | 620,099 | 367,327 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 107,611,397 | 107,352,226 | 1,076.11 | 1,073.52 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 107,611,484 | 107,352,313 | 1,076.11 | 1,073.52 |
| set | stable | 100,000 | first | 1 / call | 1 | 620,500 | 367,728 | 620,500 | 367,728 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 107,510,699 | 107,251,528 | 1,075.11 | 1,072.52 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 108,110,790 | 107,851,619 | 1,081.11 | 1,078.52 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 9,100,542,514 | 9,100,276,426 | 91,005.43 | 91,002.76 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,231,168 | 978,531 | 38,474 | 30,579.09 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,455,901 | 1,203,264 | 45,496.91 | 37,602 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,746,672 | 2,490,925 | 85,833.50 | 77,841.41 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 3,528,755 | 3,273,008 | 110,273.59 | 102,281.50 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 975,096 | 719,235 | 975,096 | 719,235 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 4,625,395,486 | 4,625,130,137 | 46,253.95 | 46,251.30 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 6,601,023,504 | 6,575,429,528 | 66,010.24 | 65,754.30 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 345,518 | 92,891 | 345,518 | 92,891 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 970,978 | 718,206 | 30,343.06 | 22,443.94 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 108,711,377 | 108,452,206 | 1,087.11 | 1,084.52 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 720,321 | 467,549 | 22,510.03 | 14,610.91 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 916,999 | 664,227 | 28,656.22 | 20,757.09 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 115,881,473 | 115,621,439 | 1,158.81 | 1,156.21 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 925,109 | 672,337 | 28,909.66 | 21,010.53 |
| set | stable | 100,000 | last | 1 / call | 1 | 822,749 | 569,977 | 822,749 | 569,977 |
| set | stable | 100,000 | len | 1 / call | 1 | 345,527 | 92,900 | 345,527 | 92,900 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 905,637 | 647,877 | 905,637 | 647,877 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 7,877,726 | 7,621,854 | 246,178.94 | 238,182.94 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 9,153,680 | 8,897,808 | 286,052.50 | 278,056.50 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 9,070,091,822 | 9,018,624,773 | 90,700.92 | 90,186.25 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 783,646 | 530,874 | 783,646 | 530,874 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 978,358 | 725,586 | 30,573.69 | 22,674.56 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 1,012,252 | 759,514 | 31,632.88 | 23,734.81 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 977,281 | 724,543 | 30,540.03 | 22,641.97 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 1,011,846 | 759,108 | 31,620.19 | 23,722.12 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 340,651 | 88,024 | 340,651 | 88,024 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 3,104,950 | 2,849,203 | 97,029.69 | 89,037.59 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 7,757,660 | 7,501,913 | 242,426.88 | 234,434.78 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 13,670,506,102 | 13,645,223,148 | 136,705.06 | 136,452.23 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 3,104,448 | 2,848,701 | 97,014 | 89,021.91 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 7,761,126 | 7,505,379 | 242,535.19 | 234,543.09 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,762,050 | 2,506,189 | 86,314.06 | 78,318.41 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 3,542,516 | 3,286,655 | 110,703.62 | 102,707.97 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 185,011,152 | 184,751,981 | 1,850.11 | 1,847.52 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 719,518 | 466,746 | 22,484.94 | 14,585.81 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 923,938 | 671,166 | 28,873.06 | 20,973.94 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 14,073,821,016 | 14,073,554,415 | 140,738.21 | 140,735.54 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 15,712,574,592 | 15,660,846,496 | 78,562.87 | 78,304.23 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| append-log | retained | 100 | append_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | append_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | first_position | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | next_position | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| append-log | retained | 100 | prune_before_budget256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_noop | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | prune_before_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 100 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| append-log | retained | 10,000 | append_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | append_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | first_position | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | next_position | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| append-log | retained | 10,000 | prune_before_budget256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_noop | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | prune_before_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 10,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| append-log | retained | 100,000 | append_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | append_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | first_position | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | next_position | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| append-log | retained | 100,000 | prune_before_budget256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_noop | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | prune_before_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | retained | 100,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100 | append_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | append_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | first_position | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | next_position | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 24,320 (4,352) |
| append-log | stable | 100 | prune_before_budget256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_noop | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | prune_before_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 100 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| append-log | stable | 10,000 | append_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | append_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | first_position | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | next_position | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 118,528 (98,560) |
| append-log | stable | 10,000 | prune_before_budget256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_noop | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | prune_before_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 10,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| append-log | stable | 100,000 | append_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | append_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | first_position | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | next_position | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 966,400 (946,432) |
| append-log | stable | 100,000 | prune_before_budget256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_noop | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | prune_before_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| append-log | stable | 100,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| blob | retained | 100 | append_byte | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | append_chunk16000 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 54,528 (16,384) |
| blob | retained | 100 | append_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | builder_stats | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk16000 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk4096 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_prefix64 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_middle128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_past_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish_idempotent | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,712 → 38,144 (18,432) |
| blob | retained | 100 | read_range_chunk_boundary128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_first64 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_middle128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_past_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | stats | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | append_byte | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | append_chunk16000 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 54,528 (16,384) |
| blob | retained | 10,000 | append_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | builder_stats | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_full_chunk16000 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_full_chunk4096 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_prefix64 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_middle128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | cursor_seek_past_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | finish | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | finish_idempotent | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,712 → 38,144 (18,432) |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_first64 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_middle128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | read_range_past_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 10,000 | stats | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100,000 | append_byte | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | append_chunk16000 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 152,832 (16,384) |
| blob | retained | 100,000 | append_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | builder_stats | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_full_chunk16000 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_full_chunk4096 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_prefix64 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_middle128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_past_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | finish | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | finish_idempotent | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,712 → 136,448 (116,736) |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_first64 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_middle128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_past_eof | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | stats | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100 | append_byte | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | append_chunk16000 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 54,528 (16,384) |
| blob | stable | 100 | append_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | builder_stats | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk16000 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk4096 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_prefix64 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_middle128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_past_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish_idempotent | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,712 → 38,144 (18,432) |
| blob | stable | 100 | read_range_chunk_boundary128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_first64 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_middle128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_past_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | stats | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | append_byte | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | append_chunk16000 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 54,528 (16,384) |
| blob | stable | 10,000 | append_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | builder_stats | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_full_chunk16000 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_full_chunk4096 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_prefix64 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_middle128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | cursor_seek_past_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | finish | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | finish_idempotent | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,712 → 38,144 (18,432) |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_first64 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_middle128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | read_range_past_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 10,000 | stats | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100,000 | append_byte | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | append_chunk16000 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 152,832 (16,384) |
| blob | stable | 100,000 | append_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | builder_stats | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_full_chunk16000 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_full_chunk4096 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_prefix64 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_middle128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_past_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | finish | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | finish_idempotent | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,712 → 136,448 (116,736) |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_first64 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_middle128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_past_eof | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | stats | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 136,448 → 136,448 (0) |
| cell | retained | 100 | edit_each_byte | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | get | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,200 → 19,456 (256) |
| cell | retained | 100 | replace_grow | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,456 → 19,712 (256) |
| cell | retained | 100 | replace_same_size | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,456 → 19,200 (-256) |
| cell | retained | 100 | set_grow | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,456 → 19,712 (256) |
| cell | retained | 100 | set_same_size | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 100 | set_shrink | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,456 → 19,456 (0) |
| cell | retained | 10,000 | edit_each_byte | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | get | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,200 → 51,968 (32,768) |
| cell | retained | 10,000 | replace_grow | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | replace_same_size | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 51,968 → 19,200 (-32,768) |
| cell | retained | 10,000 | set_grow | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_same_size | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 10,000 | set_shrink | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 51,968 → 51,968 (0) |
| cell | retained | 100,000 | edit_each_byte | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | get | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,200 → 281,344 (262,144) |
| cell | retained | 100,000 | replace_grow | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | replace_same_size | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 281,344 → 19,200 (-262,144) |
| cell | retained | 100,000 | set_grow | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_same_size | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | retained | 100,000 | set_shrink | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100 | edit_each_byte | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | get | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,200 → 19,456 (256) |
| cell | stable | 100 | replace_grow | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,456 → 19,712 (256) |
| cell | stable | 100 | replace_same_size | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,456 → 19,200 (-256) |
| cell | stable | 100 | set_grow | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,456 → 19,712 (256) |
| cell | stable | 100 | set_same_size | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,456 → 19,456 (0) |
| cell | stable | 100 | set_shrink | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,456 → 19,456 (0) |
| cell | stable | 10,000 | edit_each_byte | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | get | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,200 → 51,968 (32,768) |
| cell | stable | 10,000 | replace_grow | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | replace_same_size | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 51,968 → 19,200 (-32,768) |
| cell | stable | 10,000 | set_grow | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_same_size | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 51,968 → 51,968 (0) |
| cell | stable | 10,000 | set_shrink | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 51,968 → 51,968 (0) |
| cell | stable | 100,000 | edit_each_byte | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | get | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,200 → 281,344 (262,144) |
| cell | stable | 100,000 | replace_grow | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | replace_same_size | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 281,344 → 19,200 (-262,144) |
| cell | stable | 100,000 | set_grow | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_same_size | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 281,344 → 281,344 (0) |
| cell | stable | 100,000 | set_shrink | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 281,344 → 281,344 (0) |
| deque | retained | 100 | back | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | front | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| deque | retained | 100 | push_back_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_back_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 10,000 | back | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | front | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_back_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_back_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_front_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | pop_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| deque | retained | 10,000 | push_back_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_back_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_front_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | push_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_budget256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 10,000 | truncate_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| deque | retained | 100,000 | back | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | front | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| deque | retained | 100,000 | push_back_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_back_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100 | back | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | front | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 24,320 (4,352) |
| deque | stable | 100 | push_back_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_back_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| deque | stable | 10,000 | back | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | front | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_back_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_back_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_front_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | pop_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 118,528 (98,560) |
| deque | stable | 10,000 | push_back_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_back_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_front_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | push_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_budget256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 10,000 | truncate_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| deque | stable | 100,000 | back | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | front | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 966,400 (946,432) |
| deque | stable | 100,000 | push_back_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_back_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100 | capacity | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | next_sequence | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | oldest_sequence | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| history-ring | retained | 100 | push_overwrite_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | push_overwrite_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 100 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| history-ring | retained | 10,000 | capacity | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | next_sequence | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | oldest_sequence | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 118,528 (98,560) |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | push_overwrite_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 10,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 118,528 → 118,528 (0) |
| history-ring | retained | 100,000 | capacity | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | next_sequence | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | oldest_sequence | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | push_overwrite_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | retained | 100,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100 | capacity | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | next_sequence | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | oldest_sequence | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 24,320 (4,352) |
| history-ring | stable | 100 | push_overwrite_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | push_overwrite_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 100 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 24,320 → 24,320 (0) |
| history-ring | stable | 10,000 | capacity | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | next_sequence | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | oldest_sequence | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 118,528 (98,560) |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | push_overwrite_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 10,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 118,528 → 118,528 (0) |
| history-ring | stable | 100,000 | capacity | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_all_false | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_all_true | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_any_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_any_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_find_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_from_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_from_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_read_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_remaining | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_size_hint | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | iter_try_next32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | next_sequence | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | oldest_sequence | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,968 → 966,400 (946,432) |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | push_overwrite_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_end | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_middle32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| history-ring | stable | 100,000 | read_page_tail32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 966,400 → 966,400 (0) |
| map | retained | 100 | all_false_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | all_true_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | any_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | any_miss_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 20,224 (-8,192) |
| map | retained | 100 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 25,600 (-2,816) |
| map | retained | 100 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | copied | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 39,424 (11,008) |
| map | retained | 100 | copy_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 39,424 (10,496) |
| map | retained | 100 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,928 (512) |
| map | retained | 100 | extend_new32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 31,488 (3,072) |
| map | retained | 100 | filter_map_half | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 34,816 (6,400) |
| map | retained | 100 | filter_map_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 34,816 (5,888) |
| map | retained | 100 | find_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | find_last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | find_miss_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | fold | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | for_each | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | from_iter | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 38,144 (9,728) |
| map | retained | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | insert_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | new | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,928 (512) |
| map | retained | 100 | pop_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | pop_last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,712 → 28,416 (8,704) |
| map | retained | 100 | put_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | put_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 25,600 (-2,816) |
| map | retained | 100 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 26,880 (-1,536) |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | storage | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | swap_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | take_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | take_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 31,488 (3,072) |
| map | retained | 100 | try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | values_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 100 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,416 → 28,416 (0) |
| map | retained | 10,000 | all_false_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | all_true_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | any_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | any_miss_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 20,224 (-684,032) |
| map | retained | 10,000 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 702,720 (-1,536) |
| map | retained | 10,000 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | copied | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 704,256 → 1,703,680 (999,424) |
| map | retained | 10,000 | copy_into_all_bounded1024 | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 704,768 → 1,703,680 (998,912) |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,768 (512) |
| map | retained | 10,000 | extend_new32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 707,328 (3,072) |
| map | retained | 10,000 | filter_map_half | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 704,256 → 1,203,712 (499,456) |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 704,768 → 1,203,712 (498,944) |
| map | retained | 10,000 | find_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | find_last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | find_miss_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | fold | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | for_each | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | from_iter | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 704,256 → 1,703,424 (999,168) |
| map | retained | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | insert_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | keys_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | new | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,768 (512) |
| map | retained | 10,000 | pop_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | pop_last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,712 → 704,256 (684,544) |
| map | retained | 10,000 | put_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | put_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 432,896 (-271,360) |
| map | retained | 10,000 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | storage | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | swap_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | take_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | take_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 707,328 (3,072) |
| map | retained | 10,000 | try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | values_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 10,000 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 704,256 → 704,256 (0) |
| map | retained | 100,000 | all_false_first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | all_true_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | any_first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | any_miss_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | clear_all_bounded1024 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 20,224 (-6,719,744) |
| map | retained | 100,000 | clear_budget32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,737,152 (-2,816) |
| map | retained | 100,000 | collect_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | contains_key_hit | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | contains_key_miss | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | copied | 24,707,072 → 35,192,832 (10,485,760) | 65,536 → 65,536 (0) | 6,739,968 → 16,737,792 (9,997,824) |
| map | retained | 100,000 | copy_into_all_bounded1024 | 24,707,072 → 35,192,832 (10,485,760) | 65,536 → 65,536 (0) | 6,740,480 → 16,737,792 (9,997,312) |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | cursor_values_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | edit_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | edit_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | extend_existing32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | extend_mixed32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,740,224 (256) |
| map | retained | 100,000 | extend_new32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,741,504 (1,536) |
| map | retained | 100,000 | filter_map_half | 24,707,072 → 29,949,952 (5,242,880) | 65,536 → 65,536 (0) | 6,739,968 → 11,738,112 (4,998,144) |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 24,707,072 → 29,949,952 (5,242,880) | 65,536 → 65,536 (0) | 6,740,480 → 11,738,112 (4,997,632) |
| map | retained | 100,000 | find_first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | find_last | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | find_middle | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | find_miss_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | fold | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | for_each | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | from_iter | 24,707,072 → 35,192,832 (10,485,760) | 65,536 → 65,536 (0) | 6,739,968 → 16,735,488 (9,995,520) |
| map | retained | 100,000 | get_hit_batch32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | get_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | get_key_value_hit | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | get_key_value_miss | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | get_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | insert_existing_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | insert_new_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | is_empty | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | iter_from_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | iter_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | iter_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | iter_rev_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | iter_rev_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | keys_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | keys_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | keys_range_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | keys_rev_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | keys_rev_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | last | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | len | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | new | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,740,480 (512) |
| map | retained | 100,000 | pop_first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | pop_last | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | populate | 18,415,616 → 24,707,072 (6,291,456) | 65,536 → 65,536 (0) | 19,712 → 6,739,968 (6,720,256) |
| map | retained | 100,000 | put_existing_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | put_new_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | range_rev_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | range_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | read_keys_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | read_page_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | remove_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | remove_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | replace_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | replace_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | retain_all_bounded1024 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 4,138,240 (-2,601,728) |
| map | retained | 100,000 | retain_budget32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,738,688 (-1,280) |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | storage | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | swap_existing_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | swap_new_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | take_entry_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | take_entry_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | take_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | take_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | try_extend_new32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,741,504 (1,536) |
| map | retained | 100,000 | try_fold_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | try_fold_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | try_next_key_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | upsert_existing_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | upsert_new_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | values_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | values_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | retained | 100,000 | values_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100 | all_false_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | all_true_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | any_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | any_miss_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 20,224 (-8,192) |
| map | stable | 100 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 25,600 (-2,816) |
| map | stable | 100 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | copied | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 39,424 (11,008) |
| map | stable | 100 | copy_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 39,424 (10,496) |
| map | stable | 100 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,928 (512) |
| map | stable | 100 | extend_new32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 31,488 (3,072) |
| map | stable | 100 | filter_map_half | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 34,816 (6,400) |
| map | stable | 100 | filter_map_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 34,816 (5,888) |
| map | stable | 100 | find_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | find_last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | find_miss_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | fold | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | for_each | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | from_iter | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 38,144 (9,728) |
| map | stable | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | insert_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | new | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,928 (512) |
| map | stable | 100 | pop_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | pop_last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,712 → 28,416 (8,704) |
| map | stable | 100 | put_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | put_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 25,600 (-2,816) |
| map | stable | 100 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 26,880 (-1,536) |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | storage | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | swap_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | take_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | take_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 31,488 (3,072) |
| map | stable | 100 | try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | values_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 100 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,416 → 28,416 (0) |
| map | stable | 10,000 | all_false_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | all_true_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | any_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | any_miss_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 20,224 (-684,032) |
| map | stable | 10,000 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 702,720 (-1,536) |
| map | stable | 10,000 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | copied | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 704,256 → 1,703,680 (999,424) |
| map | stable | 10,000 | copy_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 704,768 → 1,703,680 (998,912) |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,768 (512) |
| map | stable | 10,000 | extend_new32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 707,328 (3,072) |
| map | stable | 10,000 | filter_map_half | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 704,256 → 1,203,712 (499,456) |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 704,768 → 1,203,712 (498,944) |
| map | stable | 10,000 | find_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | find_last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | find_miss_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | fold | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | for_each | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | from_iter | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 704,256 → 1,703,424 (999,168) |
| map | stable | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | insert_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | keys_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | new | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,768 (512) |
| map | stable | 10,000 | pop_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | pop_last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,712 → 704,256 (684,544) |
| map | stable | 10,000 | put_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | put_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 432,896 (-271,360) |
| map | stable | 10,000 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | storage | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | swap_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | take_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | take_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 707,328 (3,072) |
| map | stable | 10,000 | try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | values_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 10,000 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 704,256 → 704,256 (0) |
| map | stable | 100,000 | all_false_first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | all_true_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | any_first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | any_miss_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 20,224 (-6,719,744) |
| map | stable | 100,000 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,737,152 (-2,816) |
| map | stable | 100,000 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | copied | 18,415,616 → 18,415,616 (0) | 7,929,856 → 18,415,616 (10,485,760) | 6,739,968 → 16,737,792 (9,997,824) |
| map | stable | 100,000 | copy_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 18,415,616 (10,485,760) | 6,740,480 → 16,737,792 (9,997,312) |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,740,224 (256) |
| map | stable | 100,000 | extend_new32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,741,504 (1,536) |
| map | stable | 100,000 | filter_map_half | 18,415,616 → 18,415,616 (0) | 7,929,856 → 13,172,736 (5,242,880) | 6,739,968 → 11,738,112 (4,998,144) |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 13,172,736 (5,242,880) | 6,740,480 → 11,738,112 (4,997,632) |
| map | stable | 100,000 | find_first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | find_last | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | find_middle | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | find_miss_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | fold | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | for_each | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | from_iter | 18,415,616 → 18,415,616 (0) | 7,929,856 → 18,415,616 (10,485,760) | 6,739,968 → 16,735,488 (9,995,520) |
| map | stable | 100,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | insert_new_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | iter_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | keys_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | last | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | new | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,740,480 (512) |
| map | stable | 100,000 | pop_first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | pop_last | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 7,929,856 (6,291,456) | 19,712 → 6,739,968 (6,720,256) |
| map | stable | 100,000 | put_existing_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | put_new_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 4,138,240 (-2,601,728) |
| map | stable | 100,000 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,738,688 (-1,280) |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | storage | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | swap_new_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | take_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | take_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,741,504 (1,536) |
| map | stable | 100,000 | try_fold_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | values_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| map | stable | 100,000 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 6,739,968 → 6,739,968 (0) |
| node-store | retained | 100 | contains-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | contains-missing | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,184 → 29,184 (0) |
| node-store | retained | 100 | contains-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | edit-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | edit-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | get-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | get-missing | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,184 → 29,184 (0) |
| node-store | retained | 100 | get-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | ids-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | ids-try-next | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | insert-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 33,792 (3,072) |
| node-store | retained | 100 | insert-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-from-after-last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-from-middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-ids-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-try-next | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | iter-try-next-id | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 20,224 → 30,720 (10,496) |
| node-store | retained | 100 | remove-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 26,368 (-4,352) |
| node-store | retained | 100 | remove-missing | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,184 → 29,184 (0) |
| node-store | retained | 100 | remove-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 29,184 (-1,536) |
| node-store | retained | 100 | scan-after-last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-after-removed | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,184 → 29,184 (0) |
| node-store | retained | 100 | scan-middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-pages-256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-pages-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-prefix | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 100 | scan-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,720 → 30,720 (0) |
| node-store | retained | 10,000 | contains-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | contains-missing | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | retained | 10,000 | contains-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | edit-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | edit-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | get-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | get-missing | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | retained | 10,000 | get-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | ids-full | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | ids-try-next | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | insert-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,022,208 (3,072) |
| node-store | retained | 10,000 | insert-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,020,416 (1,280) |
| node-store | retained | 10,000 | is-empty | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-from-after-last | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-from-middle | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-full | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-ids-full | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-try-next | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | iter-try-next-id | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | len | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | populate | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 20,224 → 1,019,136 (998,912) |
| node-store | retained | 10,000 | remove-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 953,088 (-66,048) |
| node-store | retained | 10,000 | remove-missing | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | retained | 10,000 | remove-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,016,576 (-2,560) |
| node-store | retained | 10,000 | scan-after-last | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-after-removed | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | retained | 10,000 | scan-middle | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-pages-256 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-pages-32 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-prefix | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 10,000 | scan-zero | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | retained | 100,000 | contains-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | contains-missing | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | retained | 100,000 | contains-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | edit-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | edit-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | get-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | get-missing | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | retained | 100,000 | get-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | ids-full | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | ids-try-next | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | insert-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,020,608 (3,072) |
| node-store | retained | 100,000 | insert-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,018,816 (1,280) |
| node-store | retained | 100,000 | is-empty | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-from-after-last | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-from-middle | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-full | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-ids-full | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-try-next | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | iter-try-next-id | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | len | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | populate | 18,415,616 → 27,852,800 (9,437,184) | 65,536 → 65,536 (0) | 20,224 → 10,017,536 (9,997,312) |
| node-store | retained | 100,000 | remove-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 9,928,960 (-88,576) |
| node-store | retained | 100,000 | remove-missing | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | retained | 100,000 | remove-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,013,952 (-3,584) |
| node-store | retained | 100,000 | scan-after-last | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-after-removed | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | retained | 100,000 | scan-middle | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-pages-256 | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-pages-32 | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-prefix | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | retained | 100,000 | scan-zero | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100 | contains-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | contains-missing | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,184 → 29,184 (0) |
| node-store | stable | 100 | contains-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | edit-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | edit-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | get-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | get-missing | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,184 → 29,184 (0) |
| node-store | stable | 100 | get-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | ids-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | ids-try-next | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | insert-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 33,792 (3,072) |
| node-store | stable | 100 | insert-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-from-after-last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-from-middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-ids-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-try-next | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | iter-try-next-id | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 20,224 → 30,720 (10,496) |
| node-store | stable | 100 | remove-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 26,368 (-4,352) |
| node-store | stable | 100 | remove-missing | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,184 → 29,184 (0) |
| node-store | stable | 100 | remove-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 29,184 (-1,536) |
| node-store | stable | 100 | scan-after-last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-after-removed | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,184 → 29,184 (0) |
| node-store | stable | 100 | scan-middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-pages-256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-pages-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-prefix | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 100 | scan-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,720 → 30,720 (0) |
| node-store | stable | 10,000 | contains-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | contains-missing | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | stable | 10,000 | contains-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | edit-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | edit-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | get-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | get-missing | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | stable | 10,000 | get-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | ids-full | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | ids-try-next | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | insert-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,022,208 (3,072) |
| node-store | stable | 10,000 | insert-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,020,416 (1,280) |
| node-store | stable | 10,000 | is-empty | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-from-after-last | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-from-middle | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-full | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-ids-full | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-try-next | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | iter-try-next-id | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 20,224 → 1,019,136 (998,912) |
| node-store | stable | 10,000 | remove-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 953,088 (-66,048) |
| node-store | stable | 10,000 | remove-missing | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | stable | 10,000 | remove-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,016,576 (-2,560) |
| node-store | stable | 10,000 | scan-after-last | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-after-removed | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,016,576 → 1,016,576 (0) |
| node-store | stable | 10,000 | scan-middle | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-pages-256 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-pages-32 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-prefix | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 10,000 | scan-zero | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,019,136 → 1,019,136 (0) |
| node-store | stable | 100,000 | contains-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | contains-missing | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | stable | 100,000 | contains-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | edit-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | edit-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | get-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | get-missing | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | stable | 100,000 | get-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | ids-full | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | ids-try-next | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | insert-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,020,608 (3,072) |
| node-store | stable | 100,000 | insert-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,018,816 (1,280) |
| node-store | stable | 100,000 | is-empty | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-from-after-last | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-from-middle | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-full | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-ids-full | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-try-next | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | iter-try-next-id | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 11,075,584 (9,437,184) | 20,224 → 10,017,536 (9,997,312) |
| node-store | stable | 100,000 | remove-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 9,928,960 (-88,576) |
| node-store | stable | 100,000 | remove-missing | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | stable | 100,000 | remove-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,013,952 (-3,584) |
| node-store | stable | 100,000 | scan-after-last | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-after-removed | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,013,952 → 10,013,952 (0) |
| node-store | stable | 100,000 | scan-middle | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-pages-256 | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-pages-32 | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-prefix | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| node-store | stable | 100,000 | scan-zero | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,017,536 → 10,017,536 (0) |
| rtree | retained | 100 | insert-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 33,024 (4,096) |
| rtree | retained | 100 | insert-duplicate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 29,952 (1,024) |
| rtree | retained | 100 | insert-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,712 → 28,928 (9,216) |
| rtree | retained | 100 | remove-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 27,904 (-1,024) |
| rtree | retained | 100 | remove-budget-4096 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-budget-65536 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing-budget-1 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-boundary | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-page-node-budget | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-1 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-128 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-8 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-1 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-window | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 10,000 | insert-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | retained | 10,000 | insert-duplicate | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | insert-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | is-empty | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | len | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | populate | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 19,712 → 1,105,152 (1,085,440) |
| rtree | retained | 10,000 | remove-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | retained | 10,000 | remove-budget-4096 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-budget-65536 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing-budget-1 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-boundary | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-page-node-budget | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-1 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-128 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-8 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-1 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-256 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-hit | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-miss | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-window | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 100,000 | insert-batch | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | retained | 100,000 | insert-duplicate | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | retained | 100,000 | insert-single | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | is-empty | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | len | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | populate | 18,415,616 → 28,901,376 (10,485,760) | 65,536 → 65,536 (0) | 19,712 → 10,848,000 (10,828,288) |
| rtree | retained | 100,000 | remove-batch | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | retained | 100,000 | remove-budget-4096 | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-budget-65536 | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing-budget-1 | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-single | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-boundary | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-page-node-budget | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-1 | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-128 | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-8 | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-1 | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-256 | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-hit | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-miss | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-window | 28,901,376 → 28,901,376 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100 | insert-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 33,024 (4,096) |
| rtree | stable | 100 | insert-duplicate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 29,952 (1,024) |
| rtree | stable | 100 | insert-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,712 → 28,928 (9,216) |
| rtree | stable | 100 | remove-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 27,904 (-1,024) |
| rtree | stable | 100 | remove-budget-4096 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-budget-65536 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing-budget-1 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-boundary | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-page-node-budget | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-1 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-128 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-8 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-1 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-window | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 10,000 | insert-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | stable | 10,000 | insert-duplicate | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | insert-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | is-empty | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 19,712 → 1,105,152 (1,085,440) |
| rtree | stable | 10,000 | remove-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | stable | 10,000 | remove-budget-4096 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-budget-65536 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing-budget-1 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-boundary | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-page-node-budget | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-1 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-128 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-8 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-1 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-256 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-hit | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-miss | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-window | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 100,000 | insert-batch | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | stable | 100,000 | insert-duplicate | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | stable | 100,000 | insert-single | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | is-empty | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 12,124,160 (10,485,760) | 19,712 → 10,848,000 (10,828,288) |
| rtree | stable | 100,000 | remove-batch | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | stable | 100,000 | remove-budget-4096 | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-budget-65536 | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing-budget-1 | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-single | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-boundary | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-page-node-budget | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-1 | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-128 | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-8 | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-1 | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-256 | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-hit | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-miss | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-window | 18,415,616 → 18,415,616 (0) | 12,124,160 → 12,124,160 (0) | 10,848,000 → 10,848,000 (0) |
| set | retained | 100 | all-false-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | all-true-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | any-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | any-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 20,480 (-6,144) |
| set | retained | 100 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 25,600 (-1,024) |
| set | retained | 100 | clear-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | copied-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 34,560 (7,936) |
| set | retained | 100 | copy-into-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 27,136 → 34,560 (7,424) |
| set | retained | 100 | difference-half-overlap | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 38,912 (4,864) |
| set | retained | 100 | difference-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,560 → 38,912 (4,352) |
| set | retained | 100 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 28,672 (2,048) |
| set | retained | 100 | find-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | find-last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | find-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | fold-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | for-each-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | from-iter-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 34,560 (7,936) |
| set | retained | 100 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 28,672 (2,048) |
| set | retained | 100 | insert-new-one | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | intersection-half-overlap | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 38,912 (4,864) |
| set | retained | 100 | intersection-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,560 → 38,912 (4,352) |
| set | retained | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | new-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 27,136 (512) |
| set | retained | 100 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 25,600 (-1,024) |
| set | retained | 100 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 24,576 (-2,048) |
| set | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 20,224 → 26,624 (6,400) |
| set | retained | 100 | range-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | read-page-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 25,600 (-1,024) |
| set | retained | 100 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 24,576 (-2,048) |
| set | retained | 100 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | take-present-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 25,600 (-1,024) |
| set | retained | 100 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 28,672 (2,048) |
| set | retained | 100 | try-fold-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 26,624 → 26,624 (0) |
| set | retained | 100 | union-half-overlap | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 45,056 (11,008) |
| set | retained | 100 | union-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,560 → 45,056 (10,496) |
| set | retained | 10,000 | all-false-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | all-true-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | any-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | any-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 20,480 (-467,968) |
| set | retained | 10,000 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 486,400 (-2,048) |
| set | retained | 10,000 | clear-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | copied-full | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 488,448 → 1,168,128 (679,680) |
| set | retained | 10,000 | copy-into-full-bounded | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 488,960 → 1,168,128 (679,168) |
| set | retained | 10,000 | difference-half-overlap | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,167,616 → 1,507,328 (339,712) |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,168,128 → 1,507,328 (339,200) |
| set | retained | 10,000 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 490,496 (2,048) |
| set | retained | 10,000 | find-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | find-last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | find-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | fold-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | for-each-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | from-iter-full | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 488,448 → 1,168,128 (679,680) |
| set | retained | 10,000 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 490,496 (2,048) |
| set | retained | 10,000 | insert-new-one | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | intersection-half-overlap | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,167,616 → 1,507,328 (339,712) |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,168,128 → 1,507,328 (339,200) |
| set | retained | 10,000 | is-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | new-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,960 (512) |
| set | retained | 10,000 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 486,400 (-2,048) |
| set | retained | 10,000 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 487,424 (-1,024) |
| set | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 20,224 → 488,448 (468,224) |
| set | retained | 10,000 | range-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | read-page-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 486,400 (-2,048) |
| set | retained | 10,000 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 304,128 (-184,320) |
| set | retained | 10,000 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | take-present-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 486,400 (-2,048) |
| set | retained | 10,000 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 490,496 (2,048) |
| set | retained | 10,000 | try-fold-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 488,448 → 488,448 (0) |
| set | retained | 10,000 | union-half-overlap | 19,464,192 → 20,512,768 (1,048,576) | 65,536 → 65,536 (0) | 1,167,616 → 2,188,288 (1,020,672) |
| set | retained | 10,000 | union-half-overlap-bounded | 19,464,192 → 20,512,768 (1,048,576) | 65,536 → 65,536 (0) | 1,168,128 → 2,188,288 (1,020,160) |
| set | retained | 100,000 | all-false-first | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | all-true-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | any-first | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | any-miss | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | clear-full-bounded | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 20,480 (-4,747,264) |
| set | retained | 100,000 | clear-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | clear-zero | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | contains-hit-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | contains-miss-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | copied-full | 22,609,920 → 29,949,952 (7,340,032) | 65,536 → 65,536 (0) | 4,767,744 → 11,565,824 (6,798,080) |
| set | retained | 100,000 | copy-into-full-bounded | 22,609,920 → 29,949,952 (7,340,032) | 65,536 → 65,536 (0) | 4,768,256 → 11,565,824 (6,797,568) |
| set | retained | 100,000 | difference-half-overlap | 29,949,952 → 33,095,680 (3,145,728) | 65,536 → 65,536 (0) | 11,565,312 → 14,963,712 (3,398,400) |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 29,949,952 → 33,095,680 (3,145,728) | 65,536 → 65,536 (0) | 11,565,824 → 14,963,712 (3,397,888) |
| set | retained | 100,000 | extend-existing-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | extend-new-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | retained | 100,000 | find-first | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | find-last | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | find-miss | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | first | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | fold-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | for-each-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | from-iter-full | 22,609,920 → 29,949,952 (7,340,032) | 65,536 → 65,536 (0) | 4,767,744 → 11,565,824 (6,798,080) |
| set | retained | 100,000 | get-hit-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | get-miss-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | insert-existing-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | insert-new-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | retained | 100,000 | insert-new-one | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | intersection-half-overlap | 29,949,952 → 33,095,680 (3,145,728) | 65,536 → 65,536 (0) | 11,565,312 → 14,963,712 (3,398,400) |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 29,949,952 → 33,095,680 (3,145,728) | 65,536 → 65,536 (0) | 11,565,824 → 14,963,712 (3,397,888) |
| set | retained | 100,000 | is-empty | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-from-75pct-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-reverse-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | iter-reverse-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | last | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | len | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | new-empty | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,768,256 (512) |
| set | retained | 100,000 | pop-first-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | pop-last-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | populate | 18,415,616 → 22,609,920 (4,194,304) | 65,536 → 65,536 (0) | 20,224 → 4,767,744 (4,747,520) |
| set | retained | 100,000 | range-empty | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | range-middle-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | range-reverse-middle-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | read-page-middle-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | read-page-reverse-middle-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | read-page-zero | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | remove-miss-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | remove-present-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | retain-even-full-bounded | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 2,883,584 (-1,884,160) |
| set | retained | 100,000 | take-miss-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | take-present-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | retained | 100,000 | try-extend-existing-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | try-extend-new-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | retained | 100,000 | try-fold-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | try-next-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,767,744 → 4,767,744 (0) |
| set | retained | 100,000 | union-half-overlap | 29,949,952 → 39,387,136 (9,437,184) | 65,536 → 65,536 (0) | 11,565,312 → 21,763,072 (10,197,760) |
| set | retained | 100,000 | union-half-overlap-bounded | 29,949,952 → 39,387,136 (9,437,184) | 65,536 → 65,536 (0) | 11,565,824 → 21,763,072 (10,197,248) |
| set | stable | 100 | all-false-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | all-true-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | any-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | any-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 20,480 (-6,144) |
| set | stable | 100 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 25,600 (-1,024) |
| set | stable | 100 | clear-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | copied-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 34,560 (7,936) |
| set | stable | 100 | copy-into-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 27,136 → 34,560 (7,424) |
| set | stable | 100 | difference-half-overlap | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 38,912 (4,864) |
| set | stable | 100 | difference-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,560 → 38,912 (4,352) |
| set | stable | 100 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 28,672 (2,048) |
| set | stable | 100 | find-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | find-last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | find-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | fold-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | for-each-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | from-iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 34,560 (7,936) |
| set | stable | 100 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 28,672 (2,048) |
| set | stable | 100 | insert-new-one | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | intersection-half-overlap | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 38,912 (4,864) |
| set | stable | 100 | intersection-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,560 → 38,912 (4,352) |
| set | stable | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | new-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 27,136 (512) |
| set | stable | 100 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 25,600 (-1,024) |
| set | stable | 100 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 24,576 (-2,048) |
| set | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 20,224 → 26,624 (6,400) |
| set | stable | 100 | range-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | read-page-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 25,600 (-1,024) |
| set | stable | 100 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 24,576 (-2,048) |
| set | stable | 100 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | take-present-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 25,600 (-1,024) |
| set | stable | 100 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 28,672 (2,048) |
| set | stable | 100 | try-fold-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 26,624 → 26,624 (0) |
| set | stable | 100 | union-half-overlap | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 45,056 (11,008) |
| set | stable | 100 | union-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,560 → 45,056 (10,496) |
| set | stable | 10,000 | all-false-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | all-true-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | any-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | any-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 20,480 (-467,968) |
| set | stable | 10,000 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 486,400 (-2,048) |
| set | stable | 10,000 | clear-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | copied-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 488,448 → 1,168,128 (679,680) |
| set | stable | 10,000 | copy-into-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 488,960 → 1,168,128 (679,168) |
| set | stable | 10,000 | difference-half-overlap | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,167,616 → 1,507,328 (339,712) |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,168,128 → 1,507,328 (339,200) |
| set | stable | 10,000 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 490,496 (2,048) |
| set | stable | 10,000 | find-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | find-last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | find-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | fold-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | for-each-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | from-iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 488,448 → 1,168,128 (679,680) |
| set | stable | 10,000 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 490,496 (2,048) |
| set | stable | 10,000 | insert-new-one | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | intersection-half-overlap | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,167,616 → 1,507,328 (339,712) |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,168,128 → 1,507,328 (339,200) |
| set | stable | 10,000 | is-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | new-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,960 (512) |
| set | stable | 10,000 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 486,400 (-2,048) |
| set | stable | 10,000 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 487,424 (-1,024) |
| set | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 20,224 → 488,448 (468,224) |
| set | stable | 10,000 | range-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | read-page-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 486,400 (-2,048) |
| set | stable | 10,000 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 304,128 (-184,320) |
| set | stable | 10,000 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | take-present-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 486,400 (-2,048) |
| set | stable | 10,000 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 490,496 (2,048) |
| set | stable | 10,000 | try-fold-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 488,448 → 488,448 (0) |
| set | stable | 10,000 | union-half-overlap | 18,415,616 → 18,415,616 (0) | 2,686,976 → 3,735,552 (1,048,576) | 1,167,616 → 2,188,288 (1,020,672) |
| set | stable | 10,000 | union-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 2,686,976 → 3,735,552 (1,048,576) | 1,168,128 → 2,188,288 (1,020,160) |
| set | stable | 100,000 | all-false-first | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | all-true-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | any-first | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | any-miss | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 20,480 (-4,747,264) |
| set | stable | 100,000 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | clear-zero | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | copied-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 13,172,736 (7,340,032) | 4,767,744 → 11,565,824 (6,798,080) |
| set | stable | 100,000 | copy-into-full-bounded | 18,415,616 → 18,415,616 (0) | 5,832,704 → 13,172,736 (7,340,032) | 4,768,256 → 11,565,824 (6,797,568) |
| set | stable | 100,000 | difference-half-overlap | 18,415,616 → 18,415,616 (0) | 13,172,736 → 16,318,464 (3,145,728) | 11,565,312 → 14,963,712 (3,398,400) |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 13,172,736 → 16,318,464 (3,145,728) | 11,565,824 → 14,963,712 (3,397,888) |
| set | stable | 100,000 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | stable | 100,000 | find-first | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | find-last | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | find-miss | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | first | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | fold-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | for-each-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | from-iter-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 13,172,736 (7,340,032) | 4,767,744 → 11,565,824 (6,798,080) |
| set | stable | 100,000 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | stable | 100,000 | insert-new-one | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | intersection-half-overlap | 18,415,616 → 18,415,616 (0) | 13,172,736 → 16,318,464 (3,145,728) | 11,565,312 → 14,963,712 (3,398,400) |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 13,172,736 → 16,318,464 (3,145,728) | 11,565,824 → 14,963,712 (3,397,888) |
| set | stable | 100,000 | is-empty | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | last | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | new-empty | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,768,256 (512) |
| set | stable | 100,000 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 5,832,704 (4,194,304) | 20,224 → 4,767,744 (4,747,520) |
| set | stable | 100,000 | range-empty | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | read-page-zero | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 2,883,584 (-1,884,160) |
| set | stable | 100,000 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | take-present-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,766,720 (-1,024) |
| set | stable | 100,000 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,769,792 (2,048) |
| set | stable | 100,000 | try-fold-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,767,744 → 4,767,744 (0) |
| set | stable | 100,000 | union-half-overlap | 18,415,616 → 18,415,616 (0) | 13,172,736 → 22,609,920 (9,437,184) | 11,565,312 → 21,763,072 (10,197,760) |
| set | stable | 100,000 | union-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 13,172,736 → 22,609,920 (9,437,184) | 11,565,824 → 21,763,072 (10,197,248) |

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
- Input JSON SHA-256: `dfaf117e75f13961b611d487c5c5535b07d30f3479d5630d2f185eb39a6b7dae`; generator SHA-256: `a8358ec442cc0afec0ef60f6ded430483898620cda3d202ea96ea9000401b0f4`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,033,366 | `7e7151ef810449bf52152b889d5a4742002f3cbff58fbd77f252e1f089d302f4` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,033,411 | `b499ddc2bfdc5b95242cb632187d9f8e4c51162ace6fd69ed256c213f05a833b` |
| [blob-retained](artifacts/blob-retained.wasm) | 985,290 | `754b526d9f0b312a1a09d3860ae276a0645c49e321b7bf3f00b83c90d4dd8d9d` |
| [blob-stable](artifacts/blob-stable.wasm) | 985,314 | `6fd29a9079d90638b2f5b1b9686111b787f8af7ce65d3c02dfacd70573916736` |
| [cell-retained](artifacts/cell-retained.wasm) | 984,772 | `b7f1cd99c0f6e7dbd352f9af056a583beb1c0febf3899bfc2265ac667fa15034` |
| [cell-stable](artifacts/cell-stable.wasm) | 984,817 | `6f2691def37a754d9b3fcb73c596f4aceb4188e56e8f7a0203f4d537678665dd` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,033,190 | `bf1f340da0df0f142d331972e1a602bc0c3b36c7da586d6113b9540df6170aa1` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,033,235 | `cd3bb0080446d0fcd974c1a5a6a78518ae0984a3c7c2e8d7cf67a4ab438cf288` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,029,795 | `5053791fc4e03fb38b9b0685ca8f4ffe3d726887bfb1d65254cba00fdfc737d4` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,029,840 | `08d9a80ec2467a0bb4764ffaa9bc85698253aabe5805f2daa46da392925c55e6` |
| [map-retained](artifacts/map-retained.wasm) | 1,211,925 | `15ffe589f48a5dfb015501fa10626596741dfc2e6c9db1e4c04f15ab8896e69a` |
| [map-stable](artifacts/map-stable.wasm) | 1,210,865 | `d93c4e14be6f814e12bbf4d1f7c7e6707a8ccdfb794cfbdd6b4c043e4ec9c89c` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,063,384 | `e2c3fc579137f2fc3103c2ab972a99340e8dbff14d0a075a3c7c2e1ce99e2438` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,063,439 | `d91a1d9553c88286abc05041ac1e31fa862ebaa2bef1e770fb1c908814d5abd2` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,002,419 | `796fe3e618cbfd8a06d0564e2b0154affcebc061eb4cea5376ad695e1ef49417` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,002,443 | `e393c0bb18b7ce3140c1fca19d80b8f39362bf7edce5bca82fa0375d7484b6ab` |
| [set-retained](artifacts/set-retained.wasm) | 1,136,346 | `488f093272a686ebb059052fd02648de6f27c985354a021bef22b6a551e4ed24` |
| [set-stable](artifacts/set-stable.wasm) | 1,136,418 | `c180331ea22c7bb6236d421855e8e51ade8ff11c0fa0ffd4814937a891461913` |
