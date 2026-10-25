# cdk-rsx collection API benchmark — 2026-10-16 23:10:39 UTC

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
| append-log | retained | 100 | append_batch32 | 32 / entry | 1 | 352,241 | 256,658 | 11,007.53 | 8,020.56 |
| append-log | retained | 100 | append_single | 1 / entry | 1 | 190,565 | 94,951 | 190,565 | 94,951 |
| append-log | retained | 100 | first_position | 1 / call | 1 | 104,474 | 12,155 | 104,474 | 12,155 |
| append-log | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 182,363 | 90,044 | 5,698.84 | 2,813.88 |
| append-log | retained | 100 | get_hit_single | 1 / entry | 1 | 106,442 | 14,123 | 106,442 | 14,123 |
| append-log | retained | 100 | get_miss_single | 1 / entry | 1 | 104,702 | 12,383 | 104,702 | 12,383 |
| append-log | retained | 100 | is_empty | 1 / call | 1 | 104,356 | 12,037 | 104,356 | 12,037 |
| append-log | retained | 100 | iter_all_false | 51 / entry | 1 | 132,299 | 39,980 | 2,594.10 | 783.92 |
| append-log | retained | 100 | iter_all_true | 100 / entry | 1 | 157,179 | 64,860 | 1,571.79 | 648.60 |
| append-log | retained | 100 | iter_any_hit | 51 / entry | 1 | 132,292 | 39,973 | 2,593.96 | 783.78 |
| append-log | retained | 100 | iter_any_miss | 100 / entry | 1 | 157,172 | 64,853 | 1,571.72 | 648.53 |
| append-log | retained | 100 | iter_find_middle | 51 / entry | 1 | 132,321 | 40,002 | 2,594.53 | 784.35 |
| append-log | retained | 100 | iter_find_miss | 100 / entry | 1 | 157,201 | 64,882 | 1,572.01 | 648.82 |
| append-log | retained | 100 | iter_from_end | 1 / call | 1 | 105,266 | 12,947 | 105,266 | 12,947 |
| append-log | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 121,894 | 29,575 | 3,809.19 | 924.22 |
| append-log | retained | 100 | iter_full | 100 / entry | 1 | 155,512 | 63,193 | 1,555.12 | 631.93 |
| append-log | retained | 100 | iter_prefix32 | 32 / entry | 1 | 121,357 | 29,038 | 3,792.41 | 907.44 |
| append-log | retained | 100 | iter_read_page32 | 32 / entry | 1 | 111,416 | 19,097 | 3,481.75 | 596.78 |
| append-log | retained | 100 | iter_remaining | 1 / call | 1 | 106,182 | 13,863 | 106,182 | 13,863 |
| append-log | retained | 100 | iter_size_hint | 1 / call | 1 | 105,897 | 13,578 | 105,897 | 13,578 |
| append-log | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 155,166 | 62,847 | 1,551.66 | 628.47 |
| append-log | retained | 100 | iter_try_next32 | 32 / entry | 1 | 121,313 | 28,994 | 3,791.03 | 906.06 |
| append-log | retained | 100 | len | 1 / call | 1 | 104,365 | 12,046 | 104,365 | 12,046 |
| append-log | retained | 100 | next_position | 1 / call | 1 | 104,474 | 12,155 | 104,474 | 12,155 |
| append-log | retained | 100 | populate | 100 / entry | 1 | 883,958 | 788,485 | 8,839.58 | 7,884.85 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 233,090 | 137,476 | 2,330.90 | 1,374.76 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 199,963 | 104,349 | 6,248.84 | 3,260.91 |
| append-log | retained | 100 | prune_before_noop | 1 / call | 1 | 106,401 | 10,787 | 106,401 | 10,787 |
| append-log | retained | 100 | prune_before_single | 1 / entry | 1 | 189,740 | 94,126 | 189,740 | 94,126 |
| append-log | retained | 100 | read_page_end | 1 / call | 1 | 104,075 | 11,756 | 104,075 | 11,756 |
| append-log | retained | 100 | read_page_middle32 | 32 / entry | 1 | 111,069 | 18,750 | 3,470.91 | 585.94 |
| append-log | retained | 100 | read_page_tail32 | 8 / entry | 1 | 107,632 | 15,313 | 13,454 | 1,914.12 |
| append-log | retained | 10,000 | append_batch32 | 32 / entry | 1 | 512,804 | 417,335 | 16,025.12 | 13,041.72 |
| append-log | retained | 10,000 | append_single | 1 / entry | 1 | 360,589 | 264,975 | 360,589 | 264,975 |
| append-log | retained | 10,000 | first_position | 1 / call | 1 | 104,474 | 12,155 | 104,474 | 12,155 |
| append-log | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 358,537 | 266,336 | 11,204.28 | 8,323 |
| append-log | retained | 10,000 | get_hit_single | 1 / entry | 1 | 186,804 | 94,485 | 186,804 | 94,485 |
| append-log | retained | 10,000 | get_miss_single | 1 / entry | 1 | 104,702 | 12,383 | 104,702 | 12,383 |
| append-log | retained | 10,000 | is_empty | 1 / call | 1 | 104,476 | 12,157 | 104,476 | 12,157 |
| append-log | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,746,721 | 2,654,402 | 549.23 | 530.77 |
| append-log | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,386,441 | 5,294,122 | 538.64 | 529.41 |
| append-log | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,746,714 | 2,654,395 | 549.23 | 530.77 |
| append-log | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,386,434 | 5,294,115 | 538.64 | 529.41 |
| append-log | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,746,978 | 2,654,676 | 549.29 | 530.83 |
| append-log | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,386,698 | 5,294,396 | 538.67 | 529.44 |
| append-log | retained | 10,000 | iter_from_end | 1 / call | 1 | 105,266 | 12,947 | 105,266 | 12,947 |
| append-log | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 202,256 | 109,937 | 6,320.50 | 3,435.53 |
| append-log | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,295,674 | 5,203,355 | 529.57 | 520.34 |
| append-log | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 121,357 | 29,038 | 3,792.41 | 907.44 |
| append-log | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 191,691 | 99,372 | 5,990.34 | 3,105.38 |
| append-log | retained | 10,000 | iter_remaining | 1 / call | 1 | 186,544 | 94,225 | 186,544 | 94,225 |
| append-log | retained | 10,000 | iter_size_hint | 1 / call | 1 | 186,259 | 93,940 | 186,259 | 93,940 |
| append-log | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,186,428 | 5,094,109 | 518.64 | 509.41 |
| append-log | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 201,675 | 109,356 | 6,302.34 | 3,417.38 |
| append-log | retained | 10,000 | len | 1 / call | 1 | 104,485 | 12,166 | 104,485 | 12,166 |
| append-log | retained | 10,000 | next_position | 1 / call | 1 | 104,474 | 12,155 | 104,474 | 12,155 |
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 61,230,146 | 59,320,620 | 6,123.01 | 5,932.06 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 291,382 | 195,768 | 1,138.21 | 764.72 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 202,944 | 107,330 | 6,342 | 3,354.06 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 106,401 | 10,787 | 106,401 | 10,787 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 189,740 | 94,126 | 189,740 | 94,126 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 104,075 | 11,756 | 104,075 | 11,756 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 191,344 | 99,025 | 5,979.50 | 3,094.53 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 187,632 | 95,313 | 23,454 | 11,914.12 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 673,204 | 577,735 | 21,037.62 | 18,054.22 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 350,565 | 254,951 | 350,565 | 254,951 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 104,474 | 12,155 | 104,474 | 12,155 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,409,397 | 1,317,196 | 44,043.66 | 41,162.38 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 347,166 | 254,847 | 347,166 | 254,847 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 104,702 | 12,383 | 104,702 | 12,383 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 104,476 | 12,157 | 104,476 | 12,157 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,349,847 | 26,257,528 | 526.99 | 525.14 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,512,275 | 52,419,956 | 525.12 | 524.20 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,349,840 | 26,257,521 | 526.99 | 525.14 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,512,268 | 52,419,949 | 525.12 | 524.20 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,350,104 | 26,257,802 | 526.99 | 525.15 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,512,532 | 52,420,230 | 525.13 | 524.20 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 105,266 | 12,947 | 105,266 | 12,947 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 362,618 | 270,299 | 11,331.81 | 8,446.84 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,611,508 | 51,519,189 | 516.12 | 515.19 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 121,357 | 29,038 | 3,792.41 | 907.44 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 351,612 | 259,293 | 10,987.88 | 8,102.91 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 266,906 | 174,587 | 266,906 | 174,587 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 266,621 | 174,302 | 266,621 | 174,302 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,512,262 | 50,419,943 | 505.12 | 504.20 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 362,037 | 269,718 | 11,313.66 | 8,428.69 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 104,485 | 12,166 | 104,485 | 12,166 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 104,474 | 12,155 | 104,474 | 12,155 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 640,683,655 | 621,970,363 | 6,406.84 | 6,219.70 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 374,758 | 279,144 | 1,463.90 | 1,090.41 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 283,366 | 187,752 | 8,855.19 | 5,867.25 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 106,401 | 10,787 | 106,401 | 10,787 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 189,740 | 94,126 | 189,740 | 94,126 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 104,075 | 11,756 | 104,075 | 11,756 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 351,265 | 258,946 | 10,977.03 | 8,092.06 |
| append-log | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 187,632 | 95,313 | 23,454 | 11,914.12 |
| append-log | stable | 100 | append_batch32 | 32 / entry | 1 | 503,526 | 407,613 | 15,735.19 | 12,737.91 |
| append-log | stable | 100 | append_single | 1 / entry | 1 | 351,346 | 255,402 | 351,346 | 255,402 |
| append-log | stable | 100 | first_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 262,214 | 169,565 | 8,194.19 | 5,298.91 |
| append-log | stable | 100 | get_hit_single | 1 / entry | 1 | 187,425 | 94,776 | 187,425 | 94,776 |
| append-log | stable | 100 | get_miss_single | 1 / entry | 1 | 185,757 | 93,108 | 185,757 | 93,108 |
| append-log | stable | 100 | is_empty | 1 / call | 1 | 185,411 | 92,762 | 185,411 | 92,762 |
| append-log | stable | 100 | iter_all_false | 51 / entry | 1 | 218,394 | 125,745 | 4,282.24 | 2,465.59 |
| append-log | stable | 100 | iter_all_true | 100 / entry | 1 | 248,282 | 155,633 | 2,482.82 | 1,556.33 |
| append-log | stable | 100 | iter_any_hit | 51 / entry | 1 | 218,387 | 125,738 | 4,282.10 | 2,465.45 |
| append-log | stable | 100 | iter_any_miss | 100 / entry | 1 | 248,275 | 155,626 | 2,482.75 | 1,556.26 |
| append-log | stable | 100 | iter_find_middle | 51 / entry | 1 | 218,416 | 125,767 | 4,282.67 | 2,466.02 |
| append-log | stable | 100 | iter_find_miss | 100 / entry | 1 | 248,304 | 155,655 | 2,483.04 | 1,556.55 |
| append-log | stable | 100 | iter_from_end | 1 / call | 1 | 186,233 | 93,584 | 186,233 | 93,584 |
| append-log | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 206,013 | 113,364 | 6,437.91 | 3,542.62 |
| append-log | stable | 100 | iter_full | 100 / entry | 1 | 246,615 | 153,966 | 2,466.15 | 1,539.66 |
| append-log | stable | 100 | iter_prefix32 | 32 / entry | 1 | 205,564 | 112,915 | 6,423.88 | 3,528.59 |
| append-log | stable | 100 | iter_read_page32 | 32 / entry | 1 | 194,030 | 101,273 | 6,063.44 | 3,164.78 |
| append-log | stable | 100 | iter_remaining | 1 / call | 1 | 187,061 | 94,412 | 187,061 | 94,412 |
| append-log | stable | 100 | iter_size_hint | 1 / call | 1 | 186,896 | 94,238 | 186,896 | 94,238 |
| append-log | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 246,269 | 153,620 | 2,462.69 | 1,536.20 |
| append-log | stable | 100 | iter_try_next32 | 32 / entry | 1 | 205,432 | 112,783 | 6,419.75 | 3,524.47 |
| append-log | stable | 100 | len | 1 / call | 1 | 185,420 | 92,771 | 185,420 | 92,771 |
| append-log | stable | 100 | next_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 100 | populate | 100 / entry | 1 | 1,010,225 | 914,422 | 10,102.25 | 9,144.22 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 389,885 | 293,941 | 3,898.85 | 2,939.41 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 359,909 | 263,965 | 11,247.16 | 8,248.91 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 187,456 | 91,512 | 187,456 | 91,512 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 350,614 | 254,670 | 350,614 | 254,670 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 185,130 | 92,481 | 185,130 | 92,481 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 193,683 | 100,926 | 6,052.59 | 3,153.94 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 190,189 | 97,426 | 23,773.62 | 12,178.25 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 823,990 | 728,191 | 25,749.69 | 22,755.97 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 680,269 | 584,325 | 680,269 | 584,325 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 354,824 | 262,293 | 11,088.25 | 8,196.66 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 187,699 | 95,050 | 187,699 | 95,050 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 185,757 | 93,108 | 185,757 | 93,108 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 185,531 | 92,882 | 185,531 | 92,882 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,334,064 | 3,241,415 | 666.68 | 648.15 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,479,952 | 6,387,303 | 648.00 | 638.73 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,334,057 | 3,241,408 | 666.68 | 648.15 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,479,945 | 6,387,296 | 647.99 | 638.73 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,334,321 | 3,241,689 | 666.73 | 648.21 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,480,209 | 6,387,577 | 648.02 | 638.76 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 186,233 | 93,584 | 186,233 | 93,584 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 286,287 | 193,638 | 8,946.47 | 6,051.19 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,389,185 | 6,296,536 | 638.92 | 629.65 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 205,564 | 112,915 | 6,423.88 | 3,528.59 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 275,835 | 183,072 | 8,619.84 | 5,721 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 187,335 | 94,686 | 187,335 | 94,686 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 187,170 | 94,512 | 187,170 | 94,512 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,279,939 | 6,187,290 | 627.99 | 618.73 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 285,706 | 193,057 | 8,928.31 | 6,033.03 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 185,540 | 92,891 | 185,540 | 92,891 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 60,753,553 | 58,837,427 | 6,075.36 | 5,883.74 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 443,100 | 347,156 | 1,730.86 | 1,356.08 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 362,390 | 266,446 | 11,324.69 | 8,326.44 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 187,456 | 91,512 | 187,456 | 91,512 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 350,614 | 254,670 | 350,614 | 254,670 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 185,130 | 92,481 | 185,130 | 92,481 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 275,488 | 182,725 | 8,609 | 5,710.16 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 190,075 | 97,426 | 23,759.38 | 12,178.25 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 664,302 | 568,503 | 20,759.44 | 17,765.72 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 511,346 | 415,402 | 511,346 | 415,402 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 843,044 | 750,513 | 26,345.12 | 23,453.53 |
| append-log | stable | 100,000 | get_hit_single | 1 / entry | 1 | 267,973 | 175,324 | 267,973 | 175,324 |
| append-log | stable | 100,000 | get_miss_single | 1 / entry | 1 | 185,757 | 93,108 | 185,757 | 93,108 |
| append-log | stable | 100,000 | is_empty | 1 / call | 1 | 185,531 | 92,882 | 185,531 | 92,882 |
| append-log | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,413,374 | 31,320,725 | 628.25 | 626.40 |
| append-log | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,638,242 | 62,545,593 | 626.38 | 625.46 |
| append-log | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,413,367 | 31,320,718 | 628.25 | 626.40 |
| append-log | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,638,235 | 62,545,586 | 626.38 | 625.46 |
| append-log | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,413,631 | 31,320,999 | 628.26 | 626.41 |
| append-log | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,638,499 | 62,545,867 | 626.38 | 625.46 |
| append-log | stable | 100,000 | iter_from_end | 1 / call | 1 | 186,233 | 93,584 | 186,233 | 93,584 |
| append-log | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 286,561 | 193,912 | 8,955.03 | 6,059.75 |
| append-log | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,737,475 | 61,644,826 | 617.37 | 616.45 |
| append-log | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 205,564 | 112,915 | 6,423.88 | 3,528.59 |
| append-log | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 274,201 | 181,438 | 8,568.78 | 5,669.94 |
| append-log | stable | 100,000 | iter_remaining | 1 / call | 1 | 267,609 | 174,960 | 267,609 | 174,960 |
| append-log | stable | 100,000 | iter_size_hint | 1 / call | 1 | 267,444 | 174,786 | 267,444 | 174,786 |
| append-log | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,638,229 | 60,545,580 | 606.38 | 605.46 |
| append-log | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 285,980 | 193,331 | 8,936.88 | 6,041.59 |
| append-log | stable | 100,000 | len | 1 / call | 1 | 185,540 | 92,891 | 185,540 | 92,891 |
| append-log | stable | 100,000 | next_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 639,873,126 | 621,095,154 | 6,398.73 | 6,210.95 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 525,772 | 429,828 | 2,053.80 | 1,679.02 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 442,724 | 346,780 | 13,835.12 | 10,836.88 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 187,456 | 91,512 | 187,456 | 91,512 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 350,614 | 254,670 | 350,614 | 254,670 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 185,130 | 92,481 | 185,130 | 92,481 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 273,854 | 181,091 | 8,557.94 | 5,659.09 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 190,075 | 97,426 | 23,759.38 | 12,178.25 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 354,660 | 259,543 | 354,660 | 259,543 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 564,811 | 469,429 | 35.30 | 29.34 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 104,683 | 9,566 | 104,683 | 9,566 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 104,160 | 11,916 | 104,160 | 11,916 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 210,799 | 118,555 | 2,107.99 | 1,185.55 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 198,895 | 106,651 | 1,988.95 | 1,066.51 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 194,891 | 102,647 | 3,045.17 | 1,603.86 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 105,713 | 13,469 | 105,713 | 13,469 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 195,619 | 103,375 | 3,912.38 | 2,067.50 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 104,531 | 12,287 | 104,531 | 12,287 |
| blob | retained | 100 | finish | 1 / call | 1 | 186,107 | 90,990 | 186,107 | 90,990 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 104,667 | 9,540 | 104,667 | 9,540 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 104,435 | 12,191 | 104,435 | 12,191 |
| blob | retained | 100 | len | 1 / call | 1 | 104,443 | 12,199 | 104,443 | 12,199 |
| blob | retained | 100 | populate | 100 / byte | 1 | 553,841 | 458,614 | 5,538.41 | 4,586.14 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 194,402 | 102,158 | 12,150.12 | 6,384.88 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 104,842 | 12,598 | 104,842 | 12,598 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 194,842 | 102,598 | 3,044.41 | 1,603.09 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 195,298 | 103,054 | 1,952.98 | 1,030.54 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 194,780 | 102,536 | 3,895.60 | 2,050.72 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 105,511 | 13,267 | 105,511 | 13,267 |
| blob | retained | 100 | stats | 1 / call | 1 | 104,368 | 12,124 | 104,368 | 12,124 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 355,139 | 259,774 | 355,139 | 259,774 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 564,794 | 469,429 | 35.30 | 29.34 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 105,162 | 9,797 | 105,162 | 9,797 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 104,408 | 12,158 | 104,408 | 12,158 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 309,753 | 217,509 | 30.98 | 21.75 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 309,155 | 216,911 | 30.92 | 21.69 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 194,891 | 102,647 | 3,045.17 | 1,603.86 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 105,713 | 13,469 | 105,713 | 13,469 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 196,380 | 104,136 | 1,534.22 | 813.56 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 104,531 | 12,287 | 104,531 | 12,287 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 186,586 | 91,221 | 186,586 | 91,221 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 104,656 | 9,529 | 104,656 | 9,529 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 104,435 | 12,191 | 104,435 | 12,191 |
| blob | retained | 10,000 | len | 1 / call | 1 | 104,443 | 12,199 | 104,443 | 12,199 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 563,875 | 468,383 | 56.39 | 46.84 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 194,402 | 102,158 | 12,150.12 | 6,384.88 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 104,842 | 12,598 | 104,842 | 12,598 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 194,842 | 102,598 | 3,044.41 | 1,603.09 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 308,920 | 216,558 | 30.89 | 21.66 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 195,578 | 103,334 | 1,527.95 | 807.30 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 105,502 | 13,258 | 105,502 | 13,258 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 104,368 | 12,124 | 104,368 | 12,124 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 355,175 | 259,794 | 355,175 | 259,794 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 724,830 | 629,449 | 45.30 | 39.34 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 105,188 | 9,807 | 105,188 | 9,807 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 104,879 | 12,400 | 104,879 | 12,400 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,357,568 | 1,265,070 | 13.58 | 12.65 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,514,336 | 1,421,838 | 15.14 | 14.22 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 195,631 | 103,133 | 3,056.73 | 1,611.45 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 106,447 | 13,949 | 106,447 | 13,949 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 196,909 | 104,411 | 1,538.35 | 815.71 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 105,260 | 12,762 | 105,260 | 12,762 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 186,612 | 91,231 | 186,612 | 91,231 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 105,143 | 9,761 | 105,143 | 9,761 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 105,151 | 12,653 | 105,151 | 12,653 |
| blob | retained | 100,000 | len | 1 / call | 1 | 105,159 | 12,661 | 105,159 | 12,661 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 4,557,938 | 3,889,532 | 45.58 | 38.90 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 204,331 | 111,833 | 1,596.34 | 873.70 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 105,572 | 13,074 | 105,572 | 13,074 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 195,582 | 103,084 | 3,055.97 | 1,610.69 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,805,679 | 1,713,181 | 18.06 | 17.13 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 196,332 | 103,834 | 1,533.84 | 811.20 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 106,253 | 13,755 | 106,253 | 13,755 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 105,084 | 12,586 | 105,084 | 12,586 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 355,367 | 259,806 | 355,367 | 259,806 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 724,201 | 628,489 | 45.26 | 39.28 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 185,963 | 90,402 | 185,963 | 90,402 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 185,440 | 92,752 | 185,440 | 92,752 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 211,295 | 118,721 | 2,112.95 | 1,187.21 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 199,391 | 106,817 | 1,993.91 | 1,068.17 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 195,387 | 102,813 | 3,052.92 | 1,606.45 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 186,768 | 94,194 | 186,768 | 94,194 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 196,115 | 103,541 | 3,922.30 | 2,070.82 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 185,586 | 93,012 | 185,586 | 93,012 |
| blob | stable | 100 | finish | 1 / call | 1 | 267,387 | 171,826 | 267,387 | 171,826 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 185,722 | 90,265 | 185,722 | 90,265 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 185,490 | 92,916 | 185,490 | 92,916 |
| blob | stable | 100 | len | 1 / call | 1 | 185,498 | 92,924 | 185,498 | 92,924 |
| blob | stable | 100 | populate | 100 / byte | 1 | 707,735 | 611,936 | 7,077.35 | 6,119.36 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 194,898 | 102,324 | 12,181.12 | 6,395.25 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 185,897 | 93,323 | 185,897 | 93,323 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 195,338 | 102,764 | 3,052.16 | 1,605.69 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 195,794 | 103,220 | 1,957.94 | 1,032.20 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 195,276 | 102,702 | 3,905.52 | 2,054.04 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 186,566 | 93,992 | 186,566 | 93,992 |
| blob | stable | 100 | stats | 1 / call | 1 | 185,423 | 92,849 | 185,423 | 92,849 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 355,621 | 259,926 | 355,621 | 259,926 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 724,184 | 628,489 | 45.26 | 39.28 |
| blob | stable | 10,000 | append_empty | 1 / call | 1 | 186,217 | 90,522 | 186,217 | 90,522 |
| blob | stable | 10,000 | builder_stats | 1 / call | 1 | 185,463 | 92,883 | 185,463 | 92,883 |
| blob | stable | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 310,249 | 217,675 | 31.02 | 21.77 |
| blob | stable | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 309,165 | 216,591 | 30.92 | 21.66 |
| blob | stable | 10,000 | cursor_prefix64 | 64 / byte | 1 | 195,387 | 102,813 | 3,052.92 | 1,606.45 |
| blob | stable | 10,000 | cursor_seek_eof | 1 / call | 1 | 186,768 | 94,194 | 186,768 | 94,194 |
| blob | stable | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 196,876 | 104,302 | 1,538.09 | 814.86 |
| blob | stable | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 185,586 | 93,012 | 185,586 | 93,012 |
| blob | stable | 10,000 | finish | 1 / call | 1 | 267,641 | 171,946 | 267,641 | 171,946 |
| blob | stable | 10,000 | finish_idempotent | 1 / call | 1 | 185,711 | 90,254 | 185,711 | 90,254 |
| blob | stable | 10,000 | is_empty | 1 / call | 1 | 185,490 | 92,916 | 185,490 | 92,916 |
| blob | stable | 10,000 | len | 1 / call | 1 | 185,498 | 92,924 | 185,498 | 92,924 |
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 717,755 | 621,819 | 71.78 | 62.18 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 194,898 | 102,324 | 12,181.12 | 6,395.25 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 185,897 | 93,323 | 185,897 | 93,323 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 195,338 | 102,764 | 3,052.16 | 1,605.69 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 309,416 | 216,724 | 30.94 | 21.67 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 196,074 | 103,500 | 1,531.83 | 808.59 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 186,557 | 93,983 | 186,557 | 93,983 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 185,423 | 92,849 | 185,423 | 92,849 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 435,657 | 339,946 | 435,657 | 339,946 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 887,336 | 791,625 | 55.46 | 49.48 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 186,243 | 90,532 | 186,243 | 90,532 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 185,934 | 93,125 | 185,934 | 93,125 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,435,658 | 1,342,830 | 14.36 | 13.43 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,586,594 | 1,493,766 | 15.87 | 14.94 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 196,127 | 103,299 | 3,064.48 | 1,614.05 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 187,502 | 94,674 | 187,502 | 94,674 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 277,405 | 184,577 | 2,167.23 | 1,442.01 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 186,311 | 93,474 | 186,311 | 93,474 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 267,667 | 171,956 | 267,667 | 171,956 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 186,194 | 90,473 | 186,194 | 90,473 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 186,202 | 93,365 | 186,202 | 93,365 |
| blob | stable | 100,000 | len | 1 / call | 1 | 186,210 | 93,373 | 186,210 | 93,373 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 5,496,640 | 4,825,577 | 54.97 | 48.26 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 284,426 | 191,598 | 2,222.08 | 1,496.86 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 186,627 | 93,799 | 186,627 | 93,799 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 196,078 | 103,250 | 3,063.72 | 1,613.28 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,883,769 | 1,790,941 | 18.84 | 17.91 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 276,828 | 184,000 | 2,162.72 | 1,437.50 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 187,304 | 94,467 | 187,304 | 94,467 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 186,135 | 93,298 | 186,135 | 93,298 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 195,543 | 100,018 | 1,955.43 | 1,000.18 |
| cell | retained | 100 | get | 100 / byte | 1 | 109,475 | 17,149 | 1,094.75 | 171.49 |
| cell | retained | 100 | populate | 1 / set | 1 | 357,788 | 262,563 | 357,788 | 262,563 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 376,430 | 280,915 | 376,430 | 280,915 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 195,870 | 100,355 | 195,870 | 100,355 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 355,466 | 259,941 | 355,466 | 259,941 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 372,769 | 277,254 | 372,769 | 277,254 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 192,084 | 96,582 | 192,084 | 96,582 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 192,714 | 97,189 | 192,714 | 97,189 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 485,855 | 390,330 | 48.59 | 39.03 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 288,109 | 195,783 | 28.81 | 19.58 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 544,834 | 449,609 | 544,834 | 449,609 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 485,053 | 389,263 | 485,053 | 389,263 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 484,129 | 388,339 | 484,129 | 388,339 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 515,466 | 419,941 | 515,466 | 419,941 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 382,399 | 286,609 | 382,399 | 286,609 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 381,475 | 285,685 | 381,475 | 285,685 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 367,207 | 271,417 | 367,207 | 271,417 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,478,355 | 2,382,830 | 24.78 | 23.83 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,508,109 | 1,415,783 | 15.08 | 14.16 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,394,064 | 1,298,839 | 1,394,064 | 1,298,839 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,775,053 | 2,679,263 | 2,775,053 | 2,679,263 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,774,129 | 2,678,339 | 2,774,129 | 2,678,339 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 515,466 | 419,941 | 515,466 | 419,941 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,452,399 | 1,356,609 | 1,452,399 | 1,356,609 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,451,475 | 1,355,685 | 1,451,475 | 1,355,685 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 982,207 | 886,417 | 982,207 | 886,417 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 357,787 | 261,831 | 3,577.87 | 2,618.31 |
| cell | stable | 100 | get | 100 / byte | 1 | 192,037 | 99,280 | 1,920.37 | 992.80 |
| cell | stable | 100 | populate | 1 / set | 1 | 519,652 | 423,983 | 519,652 | 423,983 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 539,095 | 443,256 | 539,095 | 443,256 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 358,343 | 262,384 | 358,343 | 262,384 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 518,068 | 422,213 | 518,068 | 422,213 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 533,777 | 437,932 | 533,777 | 437,932 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 352,888 | 257,056 | 352,888 | 257,056 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 353,518 | 257,663 | 353,518 | 257,663 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 587,953 | 491,970 | 58.80 | 49.20 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 390,300 | 297,516 | 39.03 | 29.75 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 704,642 | 608,973 | 704,642 | 608,973 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 747,107 | 651,019 | 747,107 | 651,019 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 746,183 | 650,095 | 746,183 | 650,095 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 675,798 | 579,943 | 675,798 | 579,943 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 463,428 | 367,194 | 463,428 | 367,194 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 462,504 | 366,270 | 462,504 | 366,270 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 448,236 | 352,002 | 448,236 | 352,002 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 3,080,453 | 2,984,470 | 30.80 | 29.84 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,110,300 | 2,017,516 | 21.10 | 20.18 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,551,880 | 1,456,211 | 1,551,880 | 1,456,211 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,217,107 | 3,121,019 | 3,217,107 | 3,121,019 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,216,183 | 3,120,095 | 3,216,183 | 3,120,095 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 675,798 | 579,943 | 675,798 | 579,943 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,533,428 | 1,437,194 | 1,533,428 | 1,437,194 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,532,504 | 1,436,270 | 1,532,504 | 1,436,270 |
| cell | stable | 100,000 | set_shrink | 1 / call | 1 | 1,063,236 | 967,002 | 1,063,236 | 967,002 |
| deque | retained | 100 | back | 1 / entry | 1 | 105,802 | 13,483 | 105,802 | 13,483 |
| deque | retained | 100 | front | 1 / entry | 1 | 105,776 | 13,457 | 105,776 | 13,457 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 181,413 | 89,094 | 5,669.16 | 2,784.19 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 106,422 | 14,103 | 106,422 | 14,103 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 104,665 | 12,346 | 104,665 | 12,346 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 104,331 | 12,012 | 104,331 | 12,012 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 132,417 | 40,098 | 2,596.41 | 786.24 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 157,346 | 65,027 | 1,573.46 | 650.27 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 132,410 | 40,091 | 2,596.27 | 786.10 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 157,339 | 65,020 | 1,573.39 | 650.20 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 132,439 | 40,120 | 2,596.84 | 786.67 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 157,368 | 65,049 | 1,573.68 | 650.49 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 105,335 | 13,016 | 105,335 | 13,016 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 121,995 | 29,676 | 3,812.34 | 927.38 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 155,711 | 63,392 | 1,557.11 | 633.92 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 121,488 | 29,169 | 3,796.50 | 911.53 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 111,467 | 19,148 | 3,483.34 | 598.38 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 106,228 | 13,909 | 106,228 | 13,909 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 105,943 | 13,624 | 105,943 | 13,624 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 155,333 | 63,014 | 1,553.33 | 630.14 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 121,396 | 29,077 | 3,793.62 | 908.66 |
| deque | retained | 100 | len | 1 / call | 1 | 104,338 | 12,019 | 104,338 | 12,019 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 336,261 | 240,694 | 10,508.16 | 7,521.69 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 189,860 | 94,293 | 189,860 | 94,293 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 336,945 | 241,378 | 10,529.53 | 7,543.06 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 190,010 | 94,443 | 190,010 | 94,443 |
| deque | retained | 100 | populate | 100 / entry | 1 | 863,381 | 768,088 | 8,633.81 | 7,680.88 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 344,980 | 249,444 | 10,780.62 | 7,795.12 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 189,721 | 94,154 | 189,721 | 94,154 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 345,376 | 249,840 | 10,793 | 7,807.50 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 189,731 | 94,164 | 189,731 | 94,164 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 105,715 | 13,396 | 105,715 | 13,396 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 111,660 | 19,341 | 3,489.38 | 604.41 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 108,224 | 15,905 | 13,528 | 1,988.12 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 233,277 | 137,710 | 2,332.77 | 1,377.10 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 199,920 | 104,353 | 6,247.50 | 3,261.03 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 189,567 | 94,000 | 189,567 | 94,000 |
| deque | retained | 10,000 | back | 1 / entry | 1 | 185,922 | 93,603 | 185,922 | 93,603 |
| deque | retained | 10,000 | front | 1 / entry | 1 | 105,896 | 13,577 | 105,896 | 13,577 |
| deque | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 357,587 | 265,386 | 11,174.59 | 8,293.31 |
| deque | retained | 10,000 | get_hit_single | 1 / entry | 1 | 186,784 | 94,465 | 186,784 | 94,465 |
| deque | retained | 10,000 | get_miss_single | 1 / entry | 1 | 104,665 | 12,346 | 104,665 | 12,346 |
| deque | retained | 10,000 | is_empty | 1 / call | 1 | 104,451 | 12,132 | 104,451 | 12,132 |
| deque | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,751,789 | 2,659,470 | 550.25 | 531.79 |
| deque | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,396,508 | 5,304,189 | 539.65 | 530.42 |
| deque | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,751,782 | 2,659,463 | 550.25 | 531.79 |
| deque | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,396,501 | 5,304,182 | 539.65 | 530.42 |
| deque | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,752,046 | 2,659,744 | 550.30 | 531.84 |
| deque | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,396,765 | 5,304,463 | 539.68 | 530.45 |
| deque | retained | 10,000 | iter_from_end | 1 / call | 1 | 105,335 | 13,016 | 105,335 | 13,016 |
| deque | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 202,357 | 110,038 | 6,323.66 | 3,438.69 |
| deque | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,305,773 | 5,213,454 | 530.58 | 521.35 |
| deque | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 121,488 | 29,169 | 3,796.50 | 911.53 |
| deque | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 191,742 | 99,423 | 5,991.94 | 3,106.97 |
| deque | retained | 10,000 | iter_remaining | 1 / call | 1 | 186,590 | 94,271 | 186,590 | 94,271 |
| deque | retained | 10,000 | iter_size_hint | 1 / call | 1 | 186,305 | 93,986 | 186,305 | 93,986 |
| deque | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,196,495 | 5,104,176 | 519.65 | 510.42 |
| deque | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 201,758 | 109,439 | 6,304.94 | 3,419.97 |
| deque | retained | 10,000 | len | 1 / call | 1 | 104,458 | 12,139 | 104,458 | 12,139 |
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 498,104 | 402,537 | 15,565.75 | 12,579.28 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 269,980 | 174,413 | 269,980 | 174,413 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 340,137 | 244,570 | 10,629.28 | 7,642.81 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 190,010 | 94,443 | 190,010 | 94,443 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 59,746,735 | 57,838,357 | 5,974.67 | 5,783.84 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 505,476 | 409,909 | 15,796.12 | 12,809.66 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 359,745 | 264,178 | 359,745 | 264,178 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 505,872 | 410,305 | 15,808.50 | 12,822.03 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 189,731 | 94,164 | 189,731 | 94,164 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 105,715 | 13,396 | 105,715 | 13,396 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 191,935 | 99,616 | 5,997.97 | 3,113 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 188,224 | 95,905 | 23,528 | 11,988.12 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 292,249 | 196,682 | 1,141.60 | 768.29 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 202,901 | 107,334 | 6,340.66 | 3,354.19 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 189,567 | 94,000 | 189,567 | 94,000 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 185,922 | 93,603 | 185,922 | 93,603 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 105,896 | 13,577 | 105,896 | 13,577 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,408,447 | 1,316,246 | 44,013.97 | 41,132.69 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 347,146 | 254,827 | 347,146 | 254,827 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 104,665 | 12,346 | 104,665 | 12,346 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 104,451 | 12,132 | 104,451 | 12,132 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,399,915 | 26,307,596 | 527.99 | 526.14 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,612,342 | 52,520,023 | 526.12 | 525.20 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,399,908 | 26,307,589 | 527.99 | 526.14 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,612,335 | 52,520,016 | 526.12 | 525.20 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,400,172 | 26,307,870 | 527.99 | 526.15 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,612,599 | 52,520,297 | 526.13 | 525.20 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 105,335 | 13,016 | 105,335 | 13,016 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 362,719 | 270,400 | 11,334.97 | 8,450 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,711,607 | 51,619,288 | 517.12 | 516.19 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 121,488 | 29,169 | 3,796.50 | 911.53 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 351,664 | 259,345 | 10,989.50 | 8,104.53 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 266,952 | 174,633 | 266,952 | 174,633 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 266,667 | 174,348 | 266,667 | 174,348 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,612,329 | 50,520,010 | 506.12 | 505.20 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 362,120 | 269,801 | 11,316.25 | 8,431.28 |
| deque | retained | 100,000 | len | 1 / call | 1 | 104,458 | 12,139 | 104,458 | 12,139 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 658,526 | 562,959 | 20,578.94 | 17,592.47 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 269,980 | 174,413 | 269,980 | 174,413 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 420,559 | 324,992 | 13,142.47 | 10,156 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 190,010 | 94,443 | 190,010 | 94,443 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 625,906,638 | 607,203,294 | 6,259.07 | 6,072.03 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 665,876 | 570,309 | 20,808.62 | 17,822.16 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 349,721 | 254,154 | 349,721 | 254,154 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 586,272 | 490,705 | 18,321 | 15,334.53 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 189,731 | 94,164 | 189,731 | 94,164 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 105,715 | 13,396 | 105,715 | 13,396 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 351,857 | 259,538 | 10,995.53 | 8,110.56 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 188,224 | 95,905 | 23,528 | 11,988.12 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 375,625 | 280,058 | 1,467.29 | 1,093.98 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 283,323 | 187,756 | 8,853.84 | 5,867.38 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 189,567 | 94,000 | 189,567 | 94,000 |
| deque | stable | 100 | back | 1 / entry | 1 | 186,873 | 94,224 | 186,873 | 94,224 |
| deque | stable | 100 | front | 1 / entry | 1 | 186,847 | 94,198 | 186,847 | 94,198 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 261,264 | 168,615 | 8,164.50 | 5,269.22 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 187,405 | 94,756 | 187,405 | 94,756 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 185,720 | 93,071 | 185,720 | 93,071 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 185,386 | 92,737 | 185,386 | 92,737 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 218,512 | 125,863 | 4,284.55 | 2,467.90 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 248,449 | 155,800 | 2,484.49 | 1,558 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 218,505 | 125,856 | 4,284.41 | 2,467.76 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 248,442 | 155,793 | 2,484.42 | 1,557.93 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 218,534 | 125,885 | 4,284.98 | 2,468.33 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 248,471 | 155,822 | 2,484.71 | 1,558.22 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 186,302 | 93,653 | 186,302 | 93,653 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 206,114 | 113,465 | 6,441.06 | 3,545.78 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 246,814 | 154,165 | 2,468.14 | 1,541.65 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 205,695 | 113,046 | 6,427.97 | 3,532.69 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 194,081 | 101,324 | 6,065.03 | 3,166.38 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 187,107 | 94,458 | 187,107 | 94,458 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 186,942 | 94,284 | 186,942 | 94,284 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 246,436 | 153,787 | 2,464.36 | 1,537.87 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 205,515 | 112,866 | 6,422.34 | 3,527.06 |
| deque | stable | 100 | len | 1 / call | 1 | 185,393 | 92,744 | 185,393 | 92,744 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 493,924 | 398,027 | 15,435.12 | 12,438.34 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 350,838 | 254,941 | 350,838 | 254,941 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 494,608 | 398,711 | 15,456.50 | 12,459.72 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 350,988 | 255,091 | 350,988 | 255,091 |
| deque | stable | 100 | populate | 100 / entry | 1 | 989,615 | 893,992 | 9,896.15 | 8,939.92 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 496,254 | 400,388 | 15,507.94 | 12,512.12 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 350,502 | 254,605 | 350,502 | 254,605 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 496,650 | 400,784 | 15,520.31 | 12,524.50 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 350,512 | 254,615 | 350,512 | 254,615 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 186,682 | 94,033 | 186,682 | 94,033 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 194,274 | 101,517 | 6,071.06 | 3,172.41 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 190,781 | 98,018 | 23,847.62 | 12,252.25 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 390,072 | 294,175 | 3,900.72 | 2,941.75 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 359,866 | 263,969 | 11,245.81 | 8,249.03 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 350,441 | 254,544 | 350,441 | 254,544 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 186,993 | 94,344 | 186,993 | 94,344 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 186,967 | 94,318 | 186,967 | 94,318 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 353,874 | 261,343 | 11,058.56 | 8,166.97 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 187,679 | 95,030 | 187,679 | 95,030 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 185,720 | 93,071 | 185,720 | 93,071 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 185,506 | 92,857 | 185,506 | 92,857 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,339,132 | 3,246,483 | 667.69 | 649.17 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,490,019 | 6,397,370 | 649.00 | 639.74 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,339,125 | 3,246,476 | 667.69 | 649.17 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,490,012 | 6,397,363 | 649.00 | 639.74 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,339,389 | 3,246,757 | 667.74 | 649.22 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,490,276 | 6,397,644 | 649.03 | 639.76 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 186,302 | 93,653 | 186,302 | 93,653 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 286,388 | 193,739 | 8,949.62 | 6,054.34 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,399,284 | 6,306,635 | 639.93 | 630.66 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 205,695 | 113,046 | 6,427.97 | 3,532.69 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 275,886 | 183,123 | 8,621.44 | 5,722.59 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 187,381 | 94,732 | 187,381 | 94,732 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 187,216 | 94,558 | 187,216 | 94,558 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,290,006 | 6,197,357 | 629.00 | 619.74 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 285,789 | 193,140 | 8,930.91 | 6,035.62 |
| deque | stable | 10,000 | len | 1 / call | 1 | 185,513 | 92,864 | 185,513 | 92,864 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 815,591 | 719,694 | 25,487.22 | 22,490.44 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 350,958 | 255,061 | 350,958 | 255,061 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 497,300 | 401,403 | 15,540.62 | 12,543.84 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 350,988 | 255,091 | 350,988 | 255,091 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 59,270,105 | 57,355,127 | 5,927.01 | 5,735.51 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 816,662 | 720,765 | 25,520.69 | 22,523.91 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 679,425 | 583,528 | 679,425 | 583,528 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 657,058 | 561,161 | 20,533.06 | 17,536.28 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 350,512 | 254,615 | 350,512 | 254,615 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 186,682 | 94,033 | 186,682 | 94,033 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 276,079 | 183,316 | 8,627.47 | 5,728.62 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 190,667 | 98,018 | 23,833.38 | 12,252.25 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 443,967 | 348,070 | 1,734.25 | 1,359.65 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 362,347 | 266,450 | 11,323.34 | 8,326.56 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 350,441 | 254,544 | 350,441 | 254,544 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 186,993 | 94,344 | 186,993 | 94,344 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 186,967 | 94,318 | 186,967 | 94,318 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 842,094 | 749,563 | 26,315.44 | 23,423.84 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 267,953 | 175,304 | 267,953 | 175,304 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 185,720 | 93,071 | 185,720 | 93,071 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 185,506 | 92,857 | 185,506 | 92,857 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,463,442 | 31,370,793 | 629.26 | 627.40 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,738,309 | 62,645,660 | 627.38 | 626.46 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,463,435 | 31,370,786 | 629.26 | 627.40 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,738,302 | 62,645,653 | 627.38 | 626.46 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,463,699 | 31,371,067 | 629.26 | 627.41 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,738,566 | 62,645,934 | 627.39 | 626.46 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 186,302 | 93,653 | 186,302 | 93,653 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 286,662 | 194,013 | 8,958.19 | 6,062.91 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,837,574 | 61,744,925 | 618.38 | 617.45 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 205,695 | 113,046 | 6,427.97 | 3,532.69 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 274,253 | 181,490 | 8,570.41 | 5,671.56 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 267,655 | 175,006 | 267,655 | 175,006 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 267,490 | 174,832 | 267,490 | 174,832 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,738,296 | 60,645,647 | 607.38 | 606.46 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 286,063 | 193,414 | 8,939.47 | 6,044.19 |
| deque | stable | 100,000 | len | 1 / call | 1 | 185,513 | 92,864 | 185,513 | 92,864 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 735,925 | 640,028 | 22,997.66 | 20,000.88 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 350,958 | 255,061 | 350,958 | 255,061 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 577,634 | 481,737 | 18,051.06 | 15,054.28 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 350,988 | 255,091 | 350,988 | 255,091 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 625,096,072 | 606,328,048 | 6,250.96 | 6,063.28 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 656,974 | 561,077 | 20,530.44 | 17,533.66 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 510,502 | 414,605 | 510,502 | 414,605 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 657,370 | 561,473 | 20,542.81 | 17,546.03 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 350,512 | 254,615 | 350,512 | 254,615 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 186,682 | 94,033 | 186,682 | 94,033 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 274,446 | 181,683 | 8,576.44 | 5,677.59 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 190,667 | 98,018 | 23,833.38 | 12,252.25 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 526,639 | 430,742 | 2,057.18 | 1,682.59 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 442,681 | 346,784 | 13,833.78 | 10,837 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 350,441 | 254,544 | 350,441 | 254,544 |
| history-ring | retained | 100 | capacity | 1 / call | 1 | 104,383 | 12,064 | 104,383 | 12,064 |
| history-ring | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 181,721 | 89,402 | 5,678.78 | 2,793.81 |
| history-ring | retained | 100 | get_hit_single | 1 / entry | 1 | 106,420 | 14,101 | 106,420 | 14,101 |
| history-ring | retained | 100 | get_miss_single | 1 / entry | 1 | 104,670 | 12,351 | 104,670 | 12,351 |
| history-ring | retained | 100 | is_empty | 1 / call | 1 | 104,331 | 12,012 | 104,331 | 12,012 |
| history-ring | retained | 100 | iter_all_false | 51 / entry | 1 | 132,398 | 40,079 | 2,596.04 | 785.86 |
| history-ring | retained | 100 | iter_all_true | 100 / entry | 1 | 157,278 | 64,959 | 1,572.78 | 649.59 |
| history-ring | retained | 100 | iter_any_hit | 51 / entry | 1 | 132,391 | 40,072 | 2,595.90 | 785.73 |
| history-ring | retained | 100 | iter_any_miss | 100 / entry | 1 | 157,271 | 64,952 | 1,572.71 | 649.52 |
| history-ring | retained | 100 | iter_find_middle | 51 / entry | 1 | 132,413 | 40,094 | 2,596.33 | 786.16 |
| history-ring | retained | 100 | iter_find_miss | 100 / entry | 1 | 157,293 | 64,974 | 1,572.93 | 649.74 |
| history-ring | retained | 100 | iter_from_end | 1 / call | 1 | 105,358 | 13,039 | 105,358 | 13,039 |
| history-ring | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 121,986 | 29,667 | 3,812.06 | 927.09 |
| history-ring | retained | 100 | iter_full | 100 / entry | 1 | 155,475 | 63,156 | 1,554.75 | 631.56 |
| history-ring | retained | 100 | iter_prefix32 | 32 / entry | 1 | 121,320 | 29,001 | 3,791.25 | 906.28 |
| history-ring | retained | 100 | iter_read_page32 | 32 / entry | 1 | 111,496 | 19,177 | 3,484.25 | 599.28 |
| history-ring | retained | 100 | iter_remaining | 1 / call | 1 | 106,259 | 13,940 | 106,259 | 13,940 |
| history-ring | retained | 100 | iter_size_hint | 1 / call | 1 | 105,974 | 13,655 | 105,974 | 13,655 |
| history-ring | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 155,258 | 62,939 | 1,552.58 | 629.39 |
| history-ring | retained | 100 | iter_try_next32 | 32 / entry | 1 | 121,405 | 29,086 | 3,793.91 | 908.94 |
| history-ring | retained | 100 | len | 1 / call | 1 | 104,338 | 12,019 | 104,338 | 12,019 |
| history-ring | retained | 100 | next_sequence | 1 / call | 1 | 104,450 | 12,131 | 104,450 | 12,131 |
| history-ring | retained | 100 | oldest_sequence | 1 / call | 1 | 104,459 | 12,140 | 104,459 | 12,140 |
| history-ring | retained | 100 | populate | 100 / entry | 1 | 812,892 | 717,417 | 8,128.92 | 7,174.17 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 340,671 | 245,078 | 10,645.97 | 7,658.69 |
| history-ring | retained | 100 | push_overwrite_single | 1 / entry | 1 | 189,860 | 94,236 | 189,860 | 94,236 |
| history-ring | retained | 100 | read_page_end | 1 / call | 1 | 105,727 | 13,408 | 105,727 | 13,408 |
| history-ring | retained | 100 | read_page_middle32 | 32 / entry | 1 | 111,670 | 19,351 | 3,489.69 | 604.72 |
| history-ring | retained | 100 | read_page_tail32 | 8 / entry | 1 | 108,233 | 15,914 | 13,529.12 | 1,989.25 |
| history-ring | retained | 10,000 | capacity | 1 / call | 1 | 104,503 | 12,184 | 104,503 | 12,184 |
| history-ring | retained | 10,000 | get_hit_batch32 | 32 / entry | 1 | 357,895 | 265,694 | 11,184.22 | 8,302.94 |
| history-ring | retained | 10,000 | get_hit_single | 1 / entry | 1 | 186,782 | 94,463 | 186,782 | 94,463 |
| history-ring | retained | 10,000 | get_miss_single | 1 / entry | 1 | 104,670 | 12,351 | 104,670 | 12,351 |
| history-ring | retained | 10,000 | is_empty | 1 / call | 1 | 104,451 | 12,132 | 104,451 | 12,132 |
| history-ring | retained | 10,000 | iter_all_false | 5,001 / entry | 1 | 2,746,820 | 2,654,501 | 549.25 | 530.79 |
| history-ring | retained | 10,000 | iter_all_true | 10,000 / entry | 1 | 5,386,540 | 5,294,221 | 538.65 | 529.42 |
| history-ring | retained | 10,000 | iter_any_hit | 5,001 / entry | 1 | 2,746,813 | 2,654,494 | 549.25 | 530.79 |
| history-ring | retained | 10,000 | iter_any_miss | 10,000 / entry | 1 | 5,386,533 | 5,294,214 | 538.65 | 529.42 |
| history-ring | retained | 10,000 | iter_find_middle | 5,001 / entry | 1 | 2,747,070 | 2,654,768 | 549.30 | 530.85 |
| history-ring | retained | 10,000 | iter_find_miss | 10,000 / entry | 1 | 5,386,790 | 5,294,488 | 538.68 | 529.45 |
| history-ring | retained | 10,000 | iter_from_end | 1 / call | 1 | 105,358 | 13,039 | 105,358 | 13,039 |
| history-ring | retained | 10,000 | iter_from_middle32 | 32 / entry | 1 | 202,348 | 110,029 | 6,323.38 | 3,438.41 |
| history-ring | retained | 10,000 | iter_full | 10,000 / entry | 1 | 5,295,637 | 5,203,318 | 529.56 | 520.33 |
| history-ring | retained | 10,000 | iter_prefix32 | 32 / entry | 1 | 121,320 | 29,001 | 3,791.25 | 906.28 |
| history-ring | retained | 10,000 | iter_read_page32 | 32 / entry | 1 | 191,771 | 99,452 | 5,992.84 | 3,107.88 |
| history-ring | retained | 10,000 | iter_remaining | 1 / call | 1 | 186,621 | 94,302 | 186,621 | 94,302 |
| history-ring | retained | 10,000 | iter_size_hint | 1 / call | 1 | 186,336 | 94,017 | 186,336 | 94,017 |
| history-ring | retained | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 5,186,520 | 5,094,201 | 518.65 | 509.42 |
| history-ring | retained | 10,000 | iter_try_next32 | 32 / entry | 1 | 201,767 | 109,448 | 6,305.22 | 3,420.25 |
| history-ring | retained | 10,000 | len | 1 / call | 1 | 104,458 | 12,139 | 104,458 | 12,139 |
| history-ring | retained | 10,000 | next_sequence | 1 / call | 1 | 104,450 | 12,131 | 104,450 | 12,131 |
| history-ring | retained | 10,000 | oldest_sequence | 1 / call | 1 | 104,459 | 12,140 | 104,459 | 12,140 |
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 54,111,131 | 52,201,565 | 5,411.11 | 5,220.16 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 504,215 | 408,736 | 15,756.72 | 12,773 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 359,841 | 264,217 | 359,841 | 264,217 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 105,727 | 13,408 | 105,727 | 13,408 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 191,945 | 99,626 | 5,998.28 | 3,113.31 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 188,233 | 95,914 | 23,529.12 | 11,989.25 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 104,503 | 12,184 | 104,503 | 12,184 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,408,755 | 1,316,554 | 44,023.59 | 41,142.31 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 347,144 | 254,825 | 347,144 | 254,825 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 104,670 | 12,351 | 104,670 | 12,351 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 104,451 | 12,132 | 104,451 | 12,132 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,349,946 | 26,257,627 | 526.99 | 525.14 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,512,374 | 52,420,055 | 525.12 | 524.20 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,349,939 | 26,257,620 | 526.99 | 525.14 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,512,367 | 52,420,048 | 525.12 | 524.20 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,350,196 | 26,257,894 | 526.99 | 525.15 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,512,624 | 52,420,322 | 525.13 | 524.20 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 105,358 | 13,039 | 105,358 | 13,039 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 362,710 | 270,391 | 11,334.69 | 8,449.72 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,611,471 | 51,519,152 | 516.11 | 515.19 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 121,320 | 29,001 | 3,791.25 | 906.28 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 351,692 | 259,373 | 10,990.38 | 8,105.41 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 266,983 | 174,664 | 266,983 | 174,664 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 266,698 | 174,379 | 266,698 | 174,379 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,512,354 | 50,420,035 | 505.12 | 504.20 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 362,129 | 269,810 | 11,316.53 | 8,431.56 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 104,458 | 12,139 | 104,458 | 12,139 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 104,450 | 12,131 | 104,450 | 12,131 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 104,459 | 12,140 | 104,459 | 12,140 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 569,492,375 | 550,778,691 | 5,694.92 | 5,507.79 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 665,037 | 569,558 | 20,782.41 | 17,798.69 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 349,860 | 254,236 | 349,860 | 254,236 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 105,727 | 13,408 | 105,727 | 13,408 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 351,866 | 259,547 | 10,995.81 | 8,110.84 |
| history-ring | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 188,233 | 95,914 | 23,529.12 | 11,989.25 |
| history-ring | stable | 100 | capacity | 1 / call | 1 | 185,438 | 92,789 | 185,438 | 92,789 |
| history-ring | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 261,572 | 168,923 | 8,174.12 | 5,278.84 |
| history-ring | stable | 100 | get_hit_single | 1 / entry | 1 | 187,403 | 94,754 | 187,403 | 94,754 |
| history-ring | stable | 100 | get_miss_single | 1 / entry | 1 | 185,725 | 93,076 | 185,725 | 93,076 |
| history-ring | stable | 100 | is_empty | 1 / call | 1 | 185,386 | 92,737 | 185,386 | 92,737 |
| history-ring | stable | 100 | iter_all_false | 51 / entry | 1 | 218,493 | 125,844 | 4,284.18 | 2,467.53 |
| history-ring | stable | 100 | iter_all_true | 100 / entry | 1 | 248,381 | 155,732 | 2,483.81 | 1,557.32 |
| history-ring | stable | 100 | iter_any_hit | 51 / entry | 1 | 218,486 | 125,837 | 4,284.04 | 2,467.39 |
| history-ring | stable | 100 | iter_any_miss | 100 / entry | 1 | 248,374 | 155,725 | 2,483.74 | 1,557.25 |
| history-ring | stable | 100 | iter_find_middle | 51 / entry | 1 | 218,508 | 125,859 | 4,284.47 | 2,467.82 |
| history-ring | stable | 100 | iter_find_miss | 100 / entry | 1 | 248,396 | 155,747 | 2,483.96 | 1,557.47 |
| history-ring | stable | 100 | iter_from_end | 1 / call | 1 | 186,325 | 93,676 | 186,325 | 93,676 |
| history-ring | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 206,105 | 113,456 | 6,440.78 | 3,545.50 |
| history-ring | stable | 100 | iter_full | 100 / entry | 1 | 246,578 | 153,929 | 2,465.78 | 1,539.29 |
| history-ring | stable | 100 | iter_prefix32 | 32 / entry | 1 | 205,527 | 112,878 | 6,422.72 | 3,527.44 |
| history-ring | stable | 100 | iter_read_page32 | 32 / entry | 1 | 194,110 | 101,353 | 6,065.94 | 3,167.28 |
| history-ring | stable | 100 | iter_remaining | 1 / call | 1 | 187,138 | 94,489 | 187,138 | 94,489 |
| history-ring | stable | 100 | iter_size_hint | 1 / call | 1 | 186,973 | 94,315 | 186,973 | 94,315 |
| history-ring | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 246,361 | 153,712 | 2,463.61 | 1,537.12 |
| history-ring | stable | 100 | iter_try_next32 | 32 / entry | 1 | 205,524 | 112,875 | 6,422.62 | 3,527.34 |
| history-ring | stable | 100 | len | 1 / call | 1 | 185,393 | 92,744 | 185,393 | 92,744 |
| history-ring | stable | 100 | next_sequence | 1 / call | 1 | 185,505 | 92,856 | 185,505 | 92,856 |
| history-ring | stable | 100 | oldest_sequence | 1 / call | 1 | 185,514 | 92,865 | 185,514 | 92,865 |
| history-ring | stable | 100 | populate | 100 / entry | 1 | 939,159 | 843,354 | 9,391.59 | 8,433.54 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 491,028 | 395,105 | 15,344.62 | 12,347.03 |
| history-ring | stable | 100 | push_overwrite_single | 1 / entry | 1 | 350,641 | 254,687 | 350,641 | 254,687 |
| history-ring | stable | 100 | read_page_end | 1 / call | 1 | 186,694 | 94,045 | 186,694 | 94,045 |
| history-ring | stable | 100 | read_page_middle32 | 32 / entry | 1 | 194,284 | 101,527 | 6,071.38 | 3,172.72 |
| history-ring | stable | 100 | read_page_tail32 | 8 / entry | 1 | 190,790 | 98,027 | 23,848.75 | 12,253.38 |
| history-ring | stable | 10,000 | capacity | 1 / call | 1 | 185,558 | 92,909 | 185,558 | 92,909 |
| history-ring | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 354,182 | 261,651 | 11,068.19 | 8,176.59 |
| history-ring | stable | 10,000 | get_hit_single | 1 / entry | 1 | 187,677 | 95,028 | 187,677 | 95,028 |
| history-ring | stable | 10,000 | get_miss_single | 1 / entry | 1 | 185,725 | 93,076 | 185,725 | 93,076 |
| history-ring | stable | 10,000 | is_empty | 1 / call | 1 | 185,506 | 92,857 | 185,506 | 92,857 |
| history-ring | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,334,163 | 3,241,514 | 666.70 | 648.17 |
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,480,051 | 6,387,402 | 648.01 | 638.74 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,334,156 | 3,241,507 | 666.70 | 648.17 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,480,044 | 6,387,395 | 648.00 | 638.74 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,334,413 | 3,241,781 | 666.75 | 648.23 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,480,301 | 6,387,669 | 648.03 | 638.77 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 186,325 | 93,676 | 186,325 | 93,676 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 286,379 | 193,730 | 8,949.34 | 6,054.06 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,389,148 | 6,296,499 | 638.91 | 629.65 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 205,527 | 112,878 | 6,422.72 | 3,527.44 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 275,915 | 183,152 | 8,622.34 | 5,723.50 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 187,412 | 94,763 | 187,412 | 94,763 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 187,247 | 94,589 | 187,247 | 94,589 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,280,031 | 6,187,382 | 628.00 | 618.74 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 285,798 | 193,149 | 8,931.19 | 6,035.91 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 185,513 | 92,864 | 185,513 | 92,864 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 185,505 | 92,856 | 185,505 | 92,856 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 185,514 | 92,865 | 185,514 | 92,865 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 53,634,538 | 51,718,372 | 5,363.45 | 5,171.84 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 813,973 | 718,164 | 25,436.66 | 22,442.62 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 679,521 | 583,567 | 679,521 | 583,567 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 186,694 | 94,045 | 186,694 | 94,045 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 276,089 | 183,326 | 8,627.78 | 5,728.94 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 190,676 | 98,027 | 23,834.50 | 12,253.38 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 185,558 | 92,909 | 185,558 | 92,909 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 842,402 | 749,871 | 26,325.06 | 23,433.47 |
| history-ring | stable | 100,000 | get_hit_single | 1 / entry | 1 | 267,951 | 175,302 | 267,951 | 175,302 |
| history-ring | stable | 100,000 | get_miss_single | 1 / entry | 1 | 185,725 | 93,076 | 185,725 | 93,076 |
| history-ring | stable | 100,000 | is_empty | 1 / call | 1 | 185,506 | 92,857 | 185,506 | 92,857 |
| history-ring | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,413,473 | 31,320,824 | 628.26 | 626.40 |
| history-ring | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,638,341 | 62,545,692 | 626.38 | 625.46 |
| history-ring | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,413,466 | 31,320,817 | 628.26 | 626.40 |
| history-ring | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,638,334 | 62,545,685 | 626.38 | 625.46 |
| history-ring | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,413,723 | 31,321,091 | 628.26 | 626.41 |
| history-ring | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,638,591 | 62,545,959 | 626.39 | 625.46 |
| history-ring | stable | 100,000 | iter_from_end | 1 / call | 1 | 186,325 | 93,676 | 186,325 | 93,676 |
| history-ring | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 286,653 | 194,004 | 8,957.91 | 6,062.62 |
| history-ring | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,737,438 | 61,644,789 | 617.37 | 616.45 |
| history-ring | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 205,527 | 112,878 | 6,422.72 | 3,527.44 |
| history-ring | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 274,281 | 181,518 | 8,571.28 | 5,672.44 |
| history-ring | stable | 100,000 | iter_remaining | 1 / call | 1 | 267,686 | 175,037 | 267,686 | 175,037 |
| history-ring | stable | 100,000 | iter_size_hint | 1 / call | 1 | 267,521 | 174,863 | 267,521 | 174,863 |
| history-ring | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,638,321 | 60,545,672 | 606.38 | 605.46 |
| history-ring | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 286,072 | 193,423 | 8,939.75 | 6,044.47 |
| history-ring | stable | 100,000 | len | 1 / call | 1 | 185,513 | 92,864 | 185,513 | 92,864 |
| history-ring | stable | 100,000 | next_sequence | 1 / call | 1 | 185,505 | 92,856 | 185,505 | 92,856 |
| history-ring | stable | 100,000 | oldest_sequence | 1 / call | 1 | 185,514 | 92,865 | 185,514 | 92,865 |
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 568,681,846 | 549,903,482 | 5,686.82 | 5,499.03 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 734,619 | 638,810 | 22,956.84 | 19,962.81 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 510,641 | 414,687 | 510,641 | 414,687 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 186,694 | 94,045 | 186,694 | 94,045 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 274,455 | 181,692 | 8,576.72 | 5,677.88 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 190,676 | 98,027 | 23,834.50 | 12,253.38 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 130,685 | 38,366 | 130,685 | 38,366 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 338,190 | 245,035 | 3,381.90 | 2,450.35 |
| map | retained | 100 | any_first | 1 / entries | 1 | 130,712 | 38,393 | 130,712 | 38,393 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 339,109 | 245,954 | 3,391.09 | 2,459.54 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 8,511,416 | 8,415,930 | 85,114.16 | 84,159.30 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 3,386,149 | 3,290,663 | 105,817.16 | 102,833.22 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 246,676 | 154,357 | 9,867.04 | 6,174.28 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 112,913 | 20,594 | 112,913 | 20,594 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 116,348 | 24,029 | 116,348 | 24,029 |
| map | retained | 100 | copied | 100 / entries | 1 | 6,264,539 | 6,165,944 | 62,645.39 | 61,659.44 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 6,197,367 | 6,100,780 | 61,973.67 | 61,007.80 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 141,379 | 49,060 | 5,655.16 | 1,962.40 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 240,528 | 148,209 | 9,621.12 | 5,928.36 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 228,886 | 133,400 | 228,886 | 133,400 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 128,118 | 32,632 | 128,118 | 32,632 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,736,753 | 1,640,337 | 54,273.53 | 51,260.53 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,685,752 | 1,590,266 | 52,679.75 | 49,695.81 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 2,221,130 | 2,125,644 | 69,410.31 | 66,426.38 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 3,275,242 | 3,176,937 | 32,752.42 | 31,769.37 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 3,205,492 | 3,109,211 | 32,054.92 | 31,092.11 |
| map | retained | 100 | find_first | 1 / entries | 1 | 130,702 | 38,383 | 130,702 | 38,383 |
| map | retained | 100 | find_last | 100 / entries | 1 | 338,845 | 245,690 | 3,388.45 | 2,456.90 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 266,392 | 174,073 | 5,223.37 | 3,413.20 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 338,992 | 245,837 | 3,389.92 | 2,458.37 |
| map | retained | 100 | first | 1 / calls | 1 | 131,202 | 38,883 | 131,202 | 38,883 |
| map | retained | 100 | fold | 100 / entries | 1 | 347,016 | 253,861 | 3,470.16 | 2,538.61 |
| map | retained | 100 | for_each | 100 / entries | 1 | 339,176 | 246,021 | 3,391.76 | 2,460.21 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 5,654,912 | 5,556,610 | 56,549.12 | 55,566.10 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 579,647 | 486,492 | 18,113.97 | 15,202.88 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 116,518 | 24,199 | 116,518 | 24,199 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 116,384 | 24,065 | 116,384 | 24,065 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 116,269 | 23,950 | 116,269 | 23,950 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 116,401 | 24,082 | 116,401 | 24,082 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 224,100 | 128,614 | 224,100 | 128,614 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 389,634 | 294,148 | 389,634 | 294,148 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 104,506 | 12,187 | 104,506 | 12,187 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 240,695 | 148,376 | 9,627.80 | 5,935.04 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 340,934 | 247,779 | 3,409.34 | 2,477.79 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 159,338 | 67,019 | 4,979.31 | 2,094.34 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 247,184 | 154,865 | 7,724.50 | 4,839.53 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 339,659 | 246,504 | 3,396.59 | 2,465.04 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 250,740 | 158,421 | 7,835.62 | 4,950.66 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 189,560 | 97,241 | 1,895.60 | 972.41 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 138,711 | 46,392 | 4,334.72 | 1,449.75 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 148,146 | 55,827 | 5,925.84 | 2,233.08 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 142,464 | 50,145 | 5,698.56 | 2,005.80 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 195,445 | 103,126 | 1,954.45 | 1,031.26 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 148,028 | 55,709 | 4,625.88 | 1,740.91 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 142,408 | 50,089 | 5,696.32 | 2,003.56 |
| map | retained | 100 | last | 1 / calls | 1 | 217,804 | 125,485 | 217,804 | 125,485 |
| map | retained | 100 | len | 1 / calls | 1 | 104,504 | 12,185 | 104,504 | 12,185 |
| map | retained | 100 | new | 1 / calls | 1 | 418,716 | 321,358 | 418,716 | 321,358 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 275,522 | 180,036 | 275,522 | 180,036 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 344,419 | 248,933 | 344,419 | 248,933 |
| map | retained | 100 | populate | 100 / entry | 1 | 5,533,214 | 5,437,096 | 55,332.14 | 54,370.96 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 223,407 | 127,921 | 223,407 | 127,921 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 388,941 | 293,455 | 388,941 | 293,455 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 278,305 | 185,986 | 11,132.20 | 7,439.44 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 282,294 | 189,975 | 11,291.76 | 7,599 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 148,415 | 56,096 | 5,936.60 | 2,243.84 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 142,234 | 49,915 | 5,689.36 | 1,996.60 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 274,679 | 182,360 | 10,987.16 | 7,294.40 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 278,792 | 186,473 | 11,151.68 | 7,458.92 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 339,345 | 243,859 | 339,345 | 243,859 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 131,963 | 36,477 | 131,963 | 36,477 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 228,833 | 133,347 | 228,833 | 133,347 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 128,057 | 32,571 | 128,057 | 32,571 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 6,764,606 | 6,669,120 | 67,646.06 | 66,691.20 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 1,992,390 | 1,896,904 | 62,262.19 | 59,278.25 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 145,377 | 53,058 | 4,543.03 | 1,658.06 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 246,952 | 154,633 | 7,717.25 | 4,832.28 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 144,891 | 52,572 | 4,527.84 | 1,642.88 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 144,881 | 52,562 | 4,527.53 | 1,642.56 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 246,064 | 153,745 | 7,689.50 | 4,804.53 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 245,923 | 153,604 | 7,685.09 | 4,800.12 |
| map | retained | 100 | storage | 1 / calls | 1 | 103,019 | 10,700 | 103,019 | 10,700 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 224,969 | 129,483 | 224,969 | 129,483 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 389,668 | 294,182 | 389,668 | 294,182 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 340,507 | 245,021 | 340,507 | 245,021 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 131,967 | 36,481 | 131,967 | 36,481 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 340,469 | 244,983 | 340,469 | 244,983 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 131,958 | 36,472 | 131,958 | 36,472 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 2,221,326 | 2,125,840 | 69,416.44 | 66,432.50 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 439,082 | 345,927 | 4,390.82 | 3,459.27 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 190,982 | 98,663 | 5,968.19 | 3,083.22 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 140,900 | 48,581 | 5,636 | 1,943.24 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 240,202 | 147,883 | 9,608.08 | 5,915.32 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 228,880 | 133,394 | 228,880 | 133,394 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 408,250 | 312,764 | 408,250 | 312,764 |
| map | retained | 100 | values_full | 100 / entries | 1 | 340,000 | 246,845 | 3,400 | 2,468.45 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 158,744 | 66,425 | 4,960.75 | 2,075.78 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 240,055 | 147,736 | 9,602.20 | 5,909.44 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 213,317 | 120,998 | 213,317 | 120,998 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 19,168,127 | 19,068,788 | 1,916.81 | 1,906.88 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 213,344 | 121,025 | 213,344 | 121,025 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 19,258,146 | 19,158,807 | 1,925.81 | 1,915.88 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 2,510,769,630 | 2,509,814,770 | 251,076.96 | 250,981.48 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 8,820,027 | 8,724,541 | 275,625.84 | 272,641.91 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 674,129 | 581,810 | 21,066.53 | 18,181.56 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 361,699 | 269,384 | 361,699 | 269,384 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 359,223 | 266,908 | 359,223 | 266,908 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 841,988,473 | 841,882,840 | 84,198.85 | 84,188.28 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 830,307,369 | 829,270,335 | 83,030.74 | 82,927.03 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 478,420 | 386,101 | 14,950.62 | 12,065.66 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 667,845 | 575,526 | 20,870.16 | 17,985.19 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 555,377 | 459,891 | 555,377 | 459,891 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 374,774 | 279,288 | 374,774 | 279,288 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 4,176,245 | 4,077,708 | 130,507.66 | 127,428.38 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,471,477 | 2,375,991 | 77,233.66 | 74,249.72 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 3,088,636 | 2,992,201 | 96,519.88 | 93,506.28 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 420,178,121 | 420,072,969 | 42,017.81 | 42,007.30 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 421,209,157 | 420,191,107 | 42,120.92 | 42,019.11 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 213,334 | 121,015 | 213,334 | 121,015 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 19,247,982 | 19,148,643 | 1,924.80 | 1,914.86 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 10,261,270 | 10,162,003 | 2,051.84 | 2,031.99 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 19,248,129 | 19,148,790 | 1,924.81 | 1,914.88 |
| map | retained | 10,000 | first | 1 / calls | 1 | 213,834 | 121,515 | 213,834 | 121,515 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 20,067,944 | 19,968,605 | 2,006.79 | 1,996.86 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 19,337,404 | 19,238,065 | 1,933.74 | 1,923.81 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 838,048,380 | 837,943,135 | 83,804.84 | 83,794.31 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 2,026,468 | 1,930,626 | 63,327.12 | 60,332.06 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 366,046 | 273,727 | 366,046 | 273,727 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 366,158 | 273,843 | 366,158 | 273,843 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 359,142 | 266,827 | 359,142 | 266,827 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 359,028 | 266,709 | 359,028 | 266,709 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 552,246 | 456,760 | 552,246 | 456,760 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 559,084 | 463,598 | 559,084 | 463,598 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 104,515 | 12,196 | 104,515 | 12,196 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 668,068 | 575,749 | 20,877.12 | 17,992.16 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 19,457,962 | 19,358,623 | 1,945.80 | 1,935.86 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 333,261 | 240,942 | 10,414.41 | 7,529.44 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 635,300 | 542,981 | 19,853.12 | 16,968.16 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 19,526,226 | 19,426,641 | 1,952.62 | 1,942.66 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 638,054 | 545,735 | 19,939.19 | 17,054.22 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 11,842,086 | 11,742,651 | 1,184.21 | 1,174.27 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 310,571 | 218,252 | 9,705.34 | 6,820.38 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 544,580 | 452,265 | 17,018.12 | 14,133.28 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 479,785 | 387,470 | 14,993.28 | 12,108.44 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 11,804,656 | 11,705,506 | 1,180.47 | 1,170.55 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 455,301 | 362,982 | 14,228.16 | 11,343.19 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 479,766 | 387,447 | 14,992.69 | 12,107.72 |
| map | retained | 10,000 | last | 1 / calls | 1 | 450,347 | 358,028 | 450,347 | 358,028 |
| map | retained | 10,000 | len | 1 / calls | 1 | 104,513 | 12,194 | 104,513 | 12,194 |
| map | retained | 10,000 | new | 1 / calls | 1 | 418,714 | 321,349 | 418,714 | 321,349 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 556,560 | 461,074 | 556,560 | 461,074 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 855,028 | 759,542 | 855,028 | 759,542 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 784,509,166 | 782,439,521 | 78,450.92 | 78,243.95 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 551,553 | 456,067 | 551,553 | 456,067 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 558,391 | 462,905 | 558,391 | 462,905 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 762,794 | 670,479 | 23,837.31 | 20,952.47 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 711,277 | 618,958 | 22,227.41 | 19,342.44 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 544,717 | 452,402 | 17,022.41 | 14,137.56 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 479,177 | 386,862 | 14,974.28 | 12,089.44 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 758,187 | 665,872 | 23,693.34 | 20,808.50 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 706,689 | 614,374 | 22,084.03 | 19,199.19 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 864,943 | 769,457 | 864,943 | 769,457 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 422,018 | 326,532 | 422,018 | 326,532 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 555,324 | 459,838 | 555,324 | 459,838 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 374,713 | 279,227 | 374,713 | 279,227 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 1,665,670,043 | 1,664,685,431 | 166,567.00 | 166,468.54 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 4,553,437 | 4,457,951 | 142,294.91 | 139,310.97 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 532,598 | 440,279 | 16,643.69 | 13,758.72 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 635,717 | 543,398 | 19,866.16 | 16,981.19 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 532,112 | 439,793 | 16,628.50 | 13,743.53 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 532,102 | 439,783 | 16,628.19 | 13,743.22 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 634,180 | 541,861 | 19,818.12 | 16,933.16 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 634,688 | 542,369 | 19,834 | 16,949.03 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 103,019 | 10,700 | 103,019 | 10,700 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 553,704 | 458,218 | 553,704 | 458,218 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 559,119 | 463,633 | 559,119 | 463,633 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 867,220 | 771,734 | 867,220 | 771,734 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 421,908 | 326,422 | 421,908 | 326,422 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 866,362 | 770,876 | 866,362 | 770,876 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 422,014 | 326,528 | 422,014 | 326,528 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 3,095,704 | 2,999,269 | 96,740.75 | 93,727.16 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 29,238,310 | 29,138,971 | 2,923.83 | 2,913.90 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 364,905 | 272,586 | 11,403.28 | 8,518.31 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 477,912 | 385,593 | 14,934.75 | 12,049.78 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 667,292 | 574,973 | 20,852.88 | 17,967.91 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 555,371 | 459,885 | 555,371 | 459,885 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 582,450 | 486,964 | 582,450 | 486,964 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 19,407,528 | 19,308,189 | 1,940.75 | 1,930.82 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 332,667 | 240,348 | 10,395.84 | 7,510.88 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 667,355 | 575,036 | 20,854.84 | 17,969.88 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 212,147 | 119,828 | 212,147 | 119,828 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 177,432,560 | 177,333,040 | 1,774.33 | 1,773.33 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 212,174 | 119,855 | 212,174 | 119,855 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 178,332,579 | 178,233,059 | 1,783.33 | 1,782.33 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 31,455,054,660 | 31,445,697,032 | 314,550.55 | 314,456.97 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 11,858,323 | 11,762,837 | 370,572.59 | 367,588.66 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 840,555 | 748,236 | 26,267.34 | 23,382.38 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 367,809 | 275,494 | 367,809 | 275,494 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 360,805 | 268,490 | 360,805 | 268,490 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 8,565,923,594 | 8,565,818,581 | 85,659.24 | 85,658.19 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 8,809,629,505 | 8,799,455,572 | 88,096.30 | 87,994.56 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 563,473 | 471,154 | 17,608.53 | 14,723.56 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 833,474 | 741,155 | 26,046.06 | 23,161.09 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 570,430 | 474,944 | 570,430 | 474,944 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 371,759 | 276,273 | 371,759 | 276,273 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 10,034,253 | 9,934,657 | 313,570.41 | 310,458.03 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,693,544 | 2,598,058 | 84,173.25 | 81,189.31 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 3,494,419 | 3,398,933 | 109,200.59 | 106,216.66 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 4,342,586,138 | 4,342,480,457 | 43,425.86 | 43,424.80 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 4,704,739,718 | 4,694,755,051 | 47,047.40 | 46,947.55 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 212,164 | 119,845 | 212,164 | 119,845 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 178,232,415 | 178,132,895 | 1,782.32 | 1,781.33 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 92,444,870 | 92,345,829 | 1,848.86 | 1,846.88 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 178,232,562 | 178,133,042 | 1,782.33 | 1,781.33 |
| map | retained | 100,000 | first | 1 / calls | 1 | 212,664 | 120,345 | 212,664 | 120,345 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 186,432,377 | 186,332,857 | 1,864.32 | 1,863.33 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 179,131,837 | 179,032,317 | 1,791.32 | 1,790.32 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 8,577,132,451 | 8,577,027,166 | 85,771.32 | 85,770.27 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 5,454,412 | 5,357,761 | 170,450.38 | 167,430.03 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 372,147 | 279,828 | 372,147 | 279,828 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 372,259 | 279,944 | 372,259 | 279,944 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 360,724 | 268,409 | 360,724 | 268,409 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 360,610 | 268,291 | 360,610 | 268,291 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 568,067 | 472,581 | 568,067 | 472,581 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 873,097 | 777,611 | 873,097 | 777,611 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 104,515 | 12,196 | 104,515 | 12,196 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 833,697 | 741,378 | 26,053.03 | 23,168.06 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 180,332,395 | 180,232,875 | 1,803.32 | 1,802.33 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 403,455 | 311,136 | 12,607.97 | 9,723 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 736,703 | 644,384 | 23,021.97 | 20,137 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 181,207,189 | 181,107,135 | 1,812.07 | 1,811.07 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 671,089 | 578,770 | 20,971.53 | 18,086.56 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 108,842,242 | 108,743,347 | 1,088.42 | 1,087.43 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 302,022 | 209,703 | 9,438.19 | 6,553.22 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 646,372 | 554,057 | 20,199.12 | 17,314.28 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 564,296 | 471,981 | 17,634.25 | 14,749.41 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 112,213,632 | 112,113,945 | 1,122.14 | 1,121.14 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 568,999 | 476,680 | 17,781.22 | 14,896.25 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 564,819 | 472,500 | 17,650.59 | 14,765.62 |
| map | retained | 100,000 | last | 1 / calls | 1 | 478,923 | 386,604 | 478,923 | 386,604 |
| map | retained | 100,000 | len | 1 / calls | 1 | 104,513 | 12,194 | 104,513 | 12,194 |
| map | retained | 100,000 | new | 1 / calls | 1 | 418,714 | 321,349 | 418,714 | 321,349 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 631,430 | 535,944 | 631,430 | 535,944 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 1,010,083 | 914,597 | 1,010,083 | 914,597 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 10,102,586,320 | 10,082,242,699 | 101,025.86 | 100,822.43 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 567,374 | 471,888 | 567,374 | 471,888 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 872,404 | 776,918 | 872,404 | 776,918 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 941,444 | 849,129 | 29,420.12 | 26,535.28 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 878,546 | 786,227 | 27,454.56 | 24,569.59 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 646,450 | 554,135 | 20,201.56 | 17,316.72 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 564,140 | 471,825 | 17,629.38 | 14,744.53 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 936,778 | 844,463 | 29,274.31 | 26,389.47 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 873,644 | 781,329 | 27,301.38 | 24,416.53 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 1,015,433 | 919,947 | 1,015,433 | 919,947 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 465,185 | 369,699 | 465,185 | 369,699 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 570,377 | 474,891 | 570,377 | 474,891 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 371,698 | 276,212 | 371,698 | 276,212 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 19,472,458,037 | 19,462,785,955 | 194,724.58 | 194,627.86 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 6,039,357 | 5,943,871 | 188,729.91 | 185,745.97 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 554,039 | 461,720 | 17,313.72 | 14,428.75 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 736,475 | 644,156 | 23,014.84 | 20,129.88 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 553,553 | 461,234 | 17,298.53 | 14,413.56 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 553,543 | 461,224 | 17,298.22 | 14,413.25 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 735,583 | 643,264 | 22,986.97 | 20,102 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 735,446 | 643,127 | 22,982.69 | 20,097.72 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 103,019 | 10,700 | 103,019 | 10,700 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 569,525 | 474,039 | 569,525 | 474,039 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 873,132 | 777,646 | 873,132 | 777,646 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 1,018,118 | 922,632 | 1,018,118 | 922,632 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 465,219 | 369,733 | 465,219 | 369,733 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 1,016,852 | 921,366 | 1,016,852 | 921,366 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 465,181 | 369,695 | 465,181 | 369,695 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,501,280 | 3,405,794 | 109,415 | 106,431.06 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 278,132,743 | 278,033,223 | 2,781.33 | 2,780.33 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 435,099 | 342,780 | 13,596.84 | 10,711.88 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 562,965 | 470,646 | 17,592.66 | 14,707.69 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 833,151 | 740,832 | 26,035.97 | 23,151 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 570,424 | 474,938 | 570,424 | 474,938 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 893,466 | 797,980 | 893,466 | 797,980 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 179,831,961 | 179,732,441 | 1,798.32 | 1,797.32 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 402,861 | 310,542 | 12,589.41 | 9,704.44 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 832,984 | 740,665 | 26,030.75 | 23,145.78 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 220,036 | 127,259 | 220,036 | 127,259 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 345,325 | 251,960 | 3,453.25 | 2,519.60 |
| map | stable | 100 | any_first | 1 / entries | 1 | 220,063 | 127,286 | 220,063 | 127,286 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 346,244 | 252,879 | 3,462.44 | 2,528.79 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 9,289,737 | 9,193,804 | 92,897.37 | 91,938.04 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 3,736,895 | 3,640,962 | 116,777.97 | 113,780.06 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 254,875 | 162,098 | 10,195 | 6,483.92 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 202,747 | 109,970 | 202,747 | 109,970 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 206,182 | 113,405 | 206,182 | 113,405 |
| map | stable | 100 | copied | 100 / entries | 1 | 6,740,762 | 6,641,957 | 67,407.62 | 66,419.57 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 6,678,692 | 6,581,895 | 66,786.92 | 65,818.95 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 231,608 | 138,831 | 9,264.32 | 5,553.24 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 248,731 | 155,954 | 9,949.24 | 6,238.16 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 398,243 | 302,310 | 398,243 | 302,310 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 217,711 | 121,778 | 217,711 | 121,778 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,972,982 | 1,876,392 | 61,655.69 | 58,637.25 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,907,689 | 1,811,756 | 59,615.28 | 56,617.38 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,445,663 | 2,349,730 | 76,426.97 | 73,429.06 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 3,383,318 | 3,284,803 | 33,833.18 | 32,848.03 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 3,316,778 | 3,220,287 | 33,167.78 | 32,202.87 |
| map | stable | 100 | find_first | 1 / entries | 1 | 220,053 | 127,276 | 220,053 | 127,276 |
| map | stable | 100 | find_last | 100 / entries | 1 | 345,980 | 252,615 | 3,459.80 | 2,526.15 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 275,781 | 183,004 | 5,407.47 | 3,588.31 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 346,127 | 252,762 | 3,461.27 | 2,527.62 |
| map | stable | 100 | first | 1 / calls | 1 | 220,553 | 127,776 | 220,553 | 127,776 |
| map | stable | 100 | fold | 100 / entries | 1 | 354,151 | 260,786 | 3,541.51 | 2,607.86 |
| map | stable | 100 | for_each | 100 / entries | 1 | 346,311 | 252,946 | 3,463.11 | 2,529.46 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 6,093,360 | 5,994,865 | 60,933.60 | 59,948.65 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 836,164 | 742,799 | 26,130.12 | 23,212.47 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 206,066 | 113,289 | 206,066 | 113,289 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 206,166 | 113,389 | 206,166 | 113,389 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 206,103 | 113,326 | 206,103 | 113,326 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 206,001 | 113,224 | 206,001 | 113,224 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 393,345 | 297,412 | 393,345 | 297,412 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 397,615 | 301,682 | 397,615 | 301,682 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 185,557 | 92,899 | 185,557 | 92,899 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 248,898 | 156,121 | 9,955.92 | 6,244.84 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 348,069 | 254,704 | 3,480.69 | 2,547.04 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 249,073 | 156,296 | 7,783.53 | 4,884.25 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 255,387 | 162,610 | 7,980.84 | 5,081.56 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 347,956 | 254,591 | 3,479.56 | 2,545.91 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 258,939 | 166,162 | 8,091.84 | 5,192.56 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 281,672 | 188,895 | 2,816.72 | 1,888.95 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 228,936 | 136,159 | 7,154.25 | 4,254.97 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 238,609 | 145,832 | 9,544.36 | 5,833.28 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 232,927 | 140,150 | 9,317.08 | 5,606 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 287,557 | 194,780 | 2,875.57 | 1,947.80 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 238,253 | 145,476 | 7,445.41 | 4,546.12 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 232,637 | 139,860 | 9,305.48 | 5,594.40 |
| map | stable | 100 | last | 1 / calls | 1 | 226,618 | 133,841 | 226,618 | 133,841 |
| map | stable | 100 | len | 1 / calls | 1 | 185,555 | 92,897 | 185,555 | 92,897 |
| map | stable | 100 | new | 1 / calls | 1 | 576,288 | 478,486 | 576,288 | 478,486 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 452,667 | 356,734 | 452,667 | 356,734 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 442,060 | 346,127 | 442,060 | 346,127 |
| map | stable | 100 | populate | 100 / entry | 1 | 6,036,456 | 5,940,134 | 60,364.56 | 59,401.34 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 392,652 | 296,719 | 392,652 | 296,719 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 396,922 | 300,989 | 396,922 | 300,989 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 275,780 | 183,003 | 11,031.20 | 7,320.12 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 275,125 | 182,348 | 11,005 | 7,293.92 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 238,878 | 146,101 | 9,555.12 | 5,844.04 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 232,697 | 139,920 | 9,307.88 | 5,596.80 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 272,154 | 179,377 | 10,886.16 | 7,175.08 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 271,857 | 179,080 | 10,874.28 | 7,163.20 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 515,412 | 419,479 | 515,412 | 419,479 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 221,556 | 125,623 | 221,556 | 125,623 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 398,190 | 302,257 | 398,190 | 302,257 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 217,650 | 121,717 | 217,650 | 121,717 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 7,497,476 | 7,401,543 | 74,974.76 | 74,015.43 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 2,178,566 | 2,082,633 | 68,080.19 | 65,082.28 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 235,606 | 142,829 | 7,362.69 | 4,463.41 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 255,155 | 162,378 | 7,973.59 | 5,074.31 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 235,120 | 142,343 | 7,347.50 | 4,448.22 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 235,110 | 142,333 | 7,347.19 | 4,447.91 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 254,267 | 161,490 | 7,945.84 | 5,046.56 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 254,126 | 161,349 | 7,941.44 | 5,042.16 |
| map | stable | 100 | storage | 1 / calls | 1 | 184,070 | 91,412 | 184,070 | 91,412 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 394,326 | 298,393 | 394,326 | 298,393 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 397,649 | 301,716 | 397,649 | 301,716 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 517,742 | 421,809 | 517,742 | 421,809 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 221,794 | 125,861 | 221,794 | 125,861 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 517,470 | 421,537 | 517,470 | 421,537 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 221,551 | 125,618 | 221,551 | 125,618 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,445,859 | 2,349,926 | 76,433.09 | 73,435.19 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 446,217 | 352,852 | 4,462.17 | 3,528.52 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 280,717 | 187,940 | 8,772.41 | 5,873.12 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 231,129 | 138,352 | 9,245.16 | 5,534.08 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 248,401 | 155,624 | 9,936.04 | 6,224.96 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 398,237 | 302,304 | 398,237 | 302,304 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 423,363 | 327,430 | 423,363 | 327,430 |
| map | stable | 100 | values_full | 100 / entries | 1 | 347,135 | 253,770 | 3,471.35 | 2,537.70 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 248,479 | 155,702 | 7,764.97 | 4,865.69 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 248,258 | 155,481 | 9,930.32 | 6,219.24 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 306,005 | 213,228 | 306,005 | 213,228 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 19,447,093 | 19,347,484 | 1,944.71 | 1,934.75 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 306,032 | 213,255 | 306,032 | 213,255 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 19,537,112 | 19,437,503 | 1,953.71 | 1,943.75 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 2,670,135,685 | 2,669,176,355 | 267,013.57 | 266,917.64 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 9,556,272 | 9,460,339 | 298,633.50 | 295,635.59 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 767,585 | 674,808 | 23,987.03 | 21,087.75 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 454,632 | 361,859 | 454,632 | 361,859 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 452,156 | 359,383 | 452,156 | 359,383 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 934,220,982 | 934,115,164 | 93,422.10 | 93,411.52 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 931,308,844 | 930,267,791 | 93,130.88 | 93,026.78 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 572,611 | 479,834 | 17,894.09 | 14,994.81 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 761,301 | 668,524 | 23,790.66 | 20,891.38 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 648,067 | 552,134 | 648,067 | 552,134 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 467,700 | 371,767 | 467,700 | 371,767 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 4,603,142 | 4,504,186 | 143,848.19 | 140,755.81 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,886,916 | 2,790,983 | 90,216.12 | 87,218.22 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 3,580,024 | 3,483,385 | 111,875.75 | 108,855.78 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 460,728,745 | 460,623,069 | 46,072.87 | 46,062.31 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 468,938,331 | 467,913,778 | 46,893.83 | 46,791.38 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 306,022 | 213,245 | 306,022 | 213,245 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 19,526,948 | 19,427,339 | 1,952.69 | 1,942.73 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 10,457,937 | 10,358,491 | 2,091.17 | 2,071.28 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 19,527,095 | 19,427,486 | 1,952.71 | 1,942.75 |
| map | stable | 10,000 | first | 1 / calls | 1 | 306,522 | 213,745 | 306,522 | 213,745 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 20,346,910 | 20,247,301 | 2,034.69 | 2,024.73 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 19,616,370 | 19,516,761 | 1,961.64 | 1,951.68 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 927,816,515 | 927,711,024 | 92,781.65 | 92,771.10 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 2,411,891 | 2,315,864 | 75,371.59 | 72,370.75 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 458,927 | 366,150 | 458,927 | 366,150 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 459,039 | 366,266 | 459,039 | 366,266 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 452,075 | 359,302 | 452,075 | 359,302 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 451,961 | 359,184 | 451,961 | 359,184 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 645,049 | 549,116 | 645,049 | 549,116 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 651,887 | 555,954 | 651,887 | 555,954 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 185,570 | 92,921 | 185,570 | 92,921 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 761,524 | 668,747 | 23,797.62 | 20,898.34 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 19,736,928 | 19,637,319 | 1,973.69 | 1,963.73 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 426,333 | 333,556 | 13,322.91 | 10,423.62 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 727,163 | 634,386 | 22,723.84 | 19,824.56 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 19,987,068 | 19,887,307 | 1,998.71 | 1,988.73 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 731,126 | 638,349 | 22,847.69 | 19,948.41 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 12,221,595 | 12,121,950 | 1,222.16 | 1,212.19 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 404,133 | 311,356 | 12,629.16 | 9,729.88 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 638,771 | 545,998 | 19,961.59 | 17,062.44 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 573,976 | 481,203 | 17,936.75 | 15,037.59 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 12,215,054 | 12,115,700 | 1,221.51 | 1,211.57 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 548,863 | 456,086 | 17,151.97 | 14,252.69 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 573,957 | 481,180 | 17,936.16 | 15,036.88 |
| map | stable | 10,000 | last | 1 / calls | 1 | 543,228 | 450,451 | 543,228 | 450,451 |
| map | stable | 10,000 | len | 1 / calls | 1 | 185,568 | 92,919 | 185,568 | 92,919 |
| map | stable | 10,000 | new | 1 / calls | 1 | 576,511 | 478,702 | 576,511 | 478,702 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 740,357 | 644,424 | 740,357 | 644,424 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 958,825 | 862,892 | 958,825 | 862,892 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 884,400,189 | 882,322,039 | 88,440.02 | 88,232.20 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 644,356 | 548,423 | 644,356 | 548,423 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 651,194 | 555,261 | 651,194 | 555,261 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 861,663 | 768,890 | 26,926.97 | 24,027.81 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 810,146 | 717,369 | 25,317.06 | 22,417.78 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 638,908 | 546,135 | 19,965.88 | 17,066.72 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 573,368 | 480,595 | 17,917.75 | 15,018.59 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 857,056 | 764,283 | 26,783 | 23,883.84 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 805,558 | 712,785 | 25,173.69 | 22,274.53 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 967,806 | 871,873 | 967,806 | 871,873 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 514,944 | 419,011 | 514,944 | 419,011 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 648,014 | 552,081 | 648,014 | 552,081 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 467,639 | 371,706 | 467,639 | 371,706 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 1,757,150,452 | 1,756,163,566 | 175,715.05 | 175,616.36 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 5,017,228 | 4,921,295 | 156,788.38 | 153,790.47 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 626,160 | 533,383 | 19,567.50 | 16,668.22 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 727,580 | 634,803 | 22,736.88 | 19,837.59 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 625,674 | 532,897 | 19,552.31 | 16,653.03 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 625,664 | 532,887 | 19,552 | 16,652.72 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 726,043 | 633,266 | 22,688.84 | 19,789.56 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 726,551 | 633,774 | 22,704.72 | 19,805.44 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 184,074 | 91,425 | 184,074 | 91,425 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 646,619 | 550,686 | 646,619 | 550,686 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 651,922 | 555,989 | 651,922 | 555,989 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 971,017 | 875,084 | 971,017 | 875,084 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 514,834 | 418,901 | 514,834 | 418,901 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 970,159 | 874,226 | 970,159 | 874,226 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 514,940 | 419,007 | 514,940 | 419,007 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 3,587,092 | 3,490,453 | 112,096.62 | 109,076.66 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 29,517,276 | 29,417,667 | 2,951.73 | 2,941.77 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 457,977 | 365,200 | 14,311.78 | 11,412.50 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 572,103 | 479,326 | 17,878.22 | 14,978.94 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 760,748 | 667,971 | 23,773.38 | 20,874.09 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 648,061 | 552,128 | 648,061 | 552,128 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 685,655 | 589,722 | 685,655 | 589,722 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 19,686,494 | 19,586,885 | 1,968.65 | 1,958.69 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 425,739 | 332,962 | 13,304.34 | 10,405.06 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 760,811 | 668,034 | 23,775.34 | 20,876.06 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 304,835 | 212,058 | 304,835 | 212,058 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 179,230,576 | 179,130,850 | 1,792.31 | 1,791.31 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 304,862 | 212,085 | 304,862 | 212,085 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 180,130,595 | 180,030,869 | 1,801.31 | 1,800.31 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 33,224,198,221 | 33,214,796,787 | 332,241.98 | 332,147.97 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 12,590,250 | 12,494,317 | 393,445.31 | 390,447.41 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 934,011 | 841,234 | 29,187.84 | 26,288.56 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 460,742 | 367,969 | 460,742 | 367,969 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 533,738 | 440,965 | 533,738 | 440,965 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 9,585,787,761 | 9,585,682,637 | 95,857.88 | 95,856.83 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 9,858,245,620 | 9,848,027,807 | 98,582.46 | 98,480.28 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 657,664 | 564,887 | 20,552 | 17,652.72 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 926,930 | 834,153 | 28,966.56 | 26,067.28 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 663,120 | 567,187 | 663,120 | 567,187 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 544,685 | 448,752 | 544,685 | 448,752 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 10,369,030 | 10,268,690 | 324,032.19 | 320,896.56 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 3,109,307 | 3,013,374 | 97,165.84 | 94,167.94 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,989,103 | 3,893,170 | 124,659.47 | 121,661.56 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 4,846,405,508 | 4,846,300,408 | 48,464.06 | 48,463.00 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 5,230,930,079 | 5,220,913,648 | 52,309.30 | 52,209.14 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 304,852 | 212,075 | 304,852 | 212,075 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 180,030,431 | 179,930,705 | 1,800.30 | 1,799.31 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 93,385,907 | 93,286,689 | 1,867.68 | 1,865.70 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 180,030,578 | 179,930,852 | 1,800.31 | 1,799.31 |
| map | stable | 100,000 | first | 1 / calls | 1 | 305,352 | 212,575 | 305,352 | 212,575 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 188,230,393 | 188,130,667 | 1,882.30 | 1,881.31 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 180,929,853 | 180,830,127 | 1,809.30 | 1,808.30 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 9,581,503,054 | 9,581,397,684 | 95,815.03 | 95,813.98 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 5,816,110 | 5,718,855 | 181,753.44 | 178,714.22 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 465,028 | 372,251 | 465,028 | 372,251 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 465,140 | 372,367 | 465,140 | 372,367 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 533,657 | 440,884 | 533,657 | 440,884 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 533,543 | 440,766 | 533,543 | 440,766 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 660,870 | 564,937 | 660,870 | 564,937 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 885,900 | 789,967 | 885,900 | 789,967 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 185,570 | 92,921 | 185,570 | 92,921 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 927,153 | 834,376 | 28,973.53 | 26,074.25 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 182,130,411 | 182,030,685 | 1,821.30 | 1,820.31 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 496,527 | 403,750 | 15,516.47 | 12,617.19 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 829,775 | 736,998 | 25,930.47 | 23,031.19 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 183,308,978 | 183,208,752 | 1,833.09 | 1,832.09 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 764,161 | 671,384 | 23,880.03 | 20,980.75 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 111,751,585 | 111,652,484 | 1,117.52 | 1,116.52 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 395,584 | 302,807 | 12,362 | 9,462.72 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 740,563 | 647,790 | 23,142.59 | 20,243.44 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 658,487 | 565,714 | 20,577.72 | 17,678.56 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 115,425,750 | 115,325,853 | 1,154.26 | 1,153.26 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 662,561 | 569,784 | 20,705.03 | 17,805.75 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 659,010 | 566,233 | 20,594.06 | 17,694.78 |
| map | stable | 100,000 | last | 1 / calls | 1 | 571,804 | 479,027 | 571,804 | 479,027 |
| map | stable | 100,000 | len | 1 / calls | 1 | 185,568 | 92,919 | 185,568 | 92,919 |
| map | stable | 100,000 | new | 1 / calls | 1 | 576,511 | 478,702 | 576,511 | 478,702 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 815,227 | 719,294 | 815,227 | 719,294 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 1,113,880 | 1,017,947 | 1,113,880 | 1,017,947 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 11,197,136,277 | 11,176,698,324 | 111,971.36 | 111,766.98 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 660,177 | 564,244 | 660,177 | 564,244 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 885,207 | 789,274 | 885,207 | 789,274 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 1,040,313 | 947,540 | 32,509.78 | 29,610.62 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 977,415 | 884,638 | 30,544.22 | 27,644.94 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 740,641 | 647,868 | 23,145.03 | 20,245.88 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 658,331 | 565,558 | 20,572.84 | 17,673.69 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 1,035,647 | 942,874 | 32,363.97 | 29,464.81 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 972,513 | 879,740 | 30,391.03 | 27,491.88 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 1,118,296 | 1,022,363 | 1,118,296 | 1,022,363 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 638,111 | 542,178 | 638,111 | 542,178 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 663,067 | 567,134 | 663,067 | 567,134 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 544,624 | 448,691 | 544,624 | 448,691 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 20,402,173,274 | 20,392,481,567 | 204,021.73 | 203,924.82 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 6,498,254 | 6,402,321 | 203,070.44 | 200,072.53 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 647,601 | 554,824 | 20,237.53 | 17,338.25 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 829,547 | 736,770 | 25,923.34 | 23,024.06 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 647,115 | 554,338 | 20,222.34 | 17,323.06 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 647,105 | 554,328 | 20,222.03 | 17,322.75 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 828,655 | 735,878 | 25,895.47 | 22,996.19 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 828,518 | 735,741 | 25,891.19 | 22,991.91 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 184,074 | 91,425 | 184,074 | 91,425 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 662,440 | 566,507 | 662,440 | 566,507 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 885,935 | 790,002 | 885,935 | 790,002 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 1,121,915 | 1,025,982 | 1,121,915 | 1,025,982 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 638,145 | 542,212 | 638,145 | 542,212 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 1,120,649 | 1,024,716 | 1,120,649 | 1,024,716 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 638,107 | 542,174 | 638,107 | 542,174 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,995,964 | 3,900,031 | 124,873.88 | 121,875.97 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 279,930,759 | 279,831,033 | 2,799.31 | 2,798.31 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 528,171 | 435,394 | 16,505.34 | 13,606.06 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 657,156 | 564,379 | 20,536.12 | 17,636.84 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 926,607 | 833,830 | 28,956.47 | 26,057.19 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 663,114 | 567,181 | 663,114 | 567,181 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 916,671 | 820,738 | 916,671 | 820,738 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 181,629,977 | 181,530,251 | 1,816.30 | 1,815.30 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 495,933 | 403,156 | 15,497.91 | 12,598.62 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 926,440 | 833,663 | 28,951.25 | 26,051.97 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 410,792 | 318,473 | 12,837.25 | 9,952.28 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 119,397 | 27,078 | 119,397 | 27,078 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 113,847 | 21,528 | 113,847 | 21,528 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,982,125 | 1,885,754 | 61,941.41 | 58,929.81 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 392,146 | 296,598 | 392,146 | 296,598 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 613,615 | 520,460 | 19,175.47 | 16,264.38 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 119,492 | 27,173 | 119,492 | 27,173 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 198,215 | 105,896 | 198,215 | 105,896 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 277,602 | 185,283 | 2,776.02 | 1,852.83 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 276,196 | 183,877 | 2,761.96 | 1,838.77 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 2,322,709 | 2,226,802 | 72,584.66 | 69,587.56 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 400,804 | 305,017 | 400,804 | 305,017 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 104,427 | 12,108 | 104,427 | 12,108 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 125,432 | 33,113 | 125,432 | 33,113 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 261,336 | 169,017 | 8,166.75 | 5,281.78 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 347,807 | 254,652 | 3,478.07 | 2,546.52 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 277,663 | 185,344 | 2,776.63 | 1,853.44 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 346,445 | 253,290 | 3,464.45 | 2,532.90 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 276,170 | 183,851 | 2,761.70 | 1,838.51 |
| node-store | retained | 100 | len | 1 / call | 1 | 104,436 | 12,117 | 104,436 | 12,117 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,990,119 | 5,893,848 | 59,901.19 | 58,938.48 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 4,313,214 | 4,217,666 | 134,787.94 | 131,802.06 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 143,122 | 47,553 | 143,122 | 47,553 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 719,262 | 623,838 | 719,262 | 623,838 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 124,490 | 32,171 | 124,490 | 32,171 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 418,931 | 326,347 | 418,931 | 326,347 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 391,481 | 299,151 | 391,481 | 299,151 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 549,794 | 456,639 | 5,497.94 | 4,566.39 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 599,110 | 505,955 | 5,991.10 | 5,059.55 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 275,943 | 183,613 | 275,943 | 183,613 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 99,810 | 7,491 | 99,810 | 7,491 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 2,143,245 | 2,048,155 | 66,976.41 | 64,004.84 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 367,245 | 274,689 | 367,245 | 274,689 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 281,385 | 188,806 | 281,385 | 188,806 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 5,548,004 | 5,447,631 | 173,375.12 | 170,238.47 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 642,003 | 546,201 | 642,003 | 546,201 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 2,545,013 | 2,447,823 | 79,531.66 | 76,494.47 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 367,340 | 274,784 | 367,340 | 274,784 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 365,619 | 273,040 | 365,619 | 273,040 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 25,495,363 | 25,395,024 | 2,549.54 | 2,539.50 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 25,395,077 | 25,294,738 | 2,539.51 | 2,529.47 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 2,988,162 | 2,892,241 | 93,380.06 | 90,382.53 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 1,019,565 | 923,420 | 1,019,565 | 923,420 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 105,171 | 12,592 | 105,171 | 12,592 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 376,976 | 284,397 | 376,976 | 284,397 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 421,897 | 329,318 | 13,184.28 | 10,291.19 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 29,947,166 | 29,846,820 | 2,994.72 | 2,984.68 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 25,495,424 | 25,395,085 | 2,549.54 | 2,539.51 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 29,846,918 | 29,746,572 | 2,984.69 | 2,974.66 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 25,395,051 | 25,294,712 | 2,539.51 | 2,529.47 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 105,180 | 12,601 | 105,180 | 12,601 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 782,046,651 | 780,069,250 | 78,204.67 | 78,006.93 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 20,988,534 | 20,885,791 | 655,891.69 | 652,680.97 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 474,237 | 378,435 | 474,237 | 378,435 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,645,939 | 1,550,137 | 1,645,939 | 1,550,137 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 376,030 | 283,451 | 376,030 | 283,451 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 658,495 | 565,945 | 658,495 | 565,945 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 563,758 | 471,179 | 563,758 | 471,179 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 77,686,530 | 77,586,387 | 7,768.65 | 7,758.64 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 85,553,343 | 85,452,745 | 8,555.33 | 8,545.27 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 379,979 | 287,400 | 379,979 | 287,400 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 100,554 | 7,975 | 100,554 | 7,975 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 5,212,176 | 5,115,807 | 162,880.50 | 159,868.97 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 284,666 | 192,097 | 284,666 | 192,097 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 358,739 | 266,151 | 358,739 | 266,151 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 13,530,102 | 13,427,867 | 422,815.69 | 419,620.84 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 719,521 | 623,720 | 719,521 | 623,720 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 7,467,547 | 7,368,307 | 233,360.84 | 230,259.59 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 284,752 | 192,183 | 284,752 | 192,183 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 442,973 | 350,385 | 442,973 | 350,385 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 261,044,957 | 260,944,325 | 2,610.45 | 2,609.44 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 260,044,671 | 259,944,039 | 2,600.45 | 2,599.44 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,975,722 | 2,879,678 | 92,991.31 | 89,989.94 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 978,587 | 882,446 | 978,587 | 882,446 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 105,167 | 12,579 | 105,167 | 12,579 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 297,107 | 204,519 | 297,107 | 204,519 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 501,859 | 409,271 | 15,683.09 | 12,789.72 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 301,519,535 | 301,418,916 | 3,015.20 | 3,014.19 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 261,045,018 | 260,944,386 | 2,610.45 | 2,609.44 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 300,519,296 | 300,418,677 | 3,005.19 | 3,004.19 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 260,044,645 | 259,944,013 | 2,600.45 | 2,599.44 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 105,176 | 12,588 | 105,176 | 12,588 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 7,989,494,293 | 7,970,094,563 | 79,894.94 | 79,700.95 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 44,093,176 | 43,988,929 | 1,377,911.75 | 1,374,654.03 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 449,955 | 354,143 | 449,955 | 354,143 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 2,276,090 | 2,180,289 | 2,276,090 | 2,180,289 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 296,154 | 203,566 | 296,154 | 203,566 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 568,982 | 476,565 | 568,982 | 476,565 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 638,393 | 545,814 | 638,393 | 545,814 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 769,722,090 | 769,621,690 | 7,697.22 | 7,696.22 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 861,301,698 | 861,201,724 | 8,613.02 | 8,612.02 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 379,456 | 286,877 | 379,456 | 286,877 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 100,550 | 7,962 | 100,550 | 7,962 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 720,797 | 628,020 | 22,524.91 | 19,625.62 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 209,185 | 116,412 | 209,185 | 116,412 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 203,719 | 110,942 | 203,719 | 110,942 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,449,356 | 2,352,540 | 76,542.38 | 73,516.88 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 407,884 | 311,878 | 407,884 | 311,878 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 862,706 | 769,341 | 26,959.56 | 24,041.91 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 209,280 | 116,507 | 209,280 | 116,507 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 206,986 | 114,209 | 206,986 | 114,209 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 371,000 | 278,223 | 3,710 | 2,782.23 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 369,616 | 276,839 | 3,696.16 | 2,768.39 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,550,479 | 2,454,217 | 79,702.47 | 76,694.28 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 408,895 | 312,522 | 408,895 | 312,522 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 185,882 | 93,119 | 185,882 | 93,119 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 215,088 | 122,311 | 215,088 | 122,311 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 268,937 | 176,160 | 8,404.28 | 5,505 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 358,536 | 265,171 | 3,585.36 | 2,651.71 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 371,061 | 278,284 | 3,710.61 | 2,782.84 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 357,190 | 263,825 | 3,571.90 | 2,638.25 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 369,590 | 276,813 | 3,695.90 | 2,768.13 |
| node-store | stable | 100 | len | 1 / call | 1 | 185,891 | 93,128 | 185,891 | 93,128 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 6,351,022 | 6,254,316 | 63,510.22 | 62,543.16 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 4,723,628 | 4,627,622 | 147,613.38 | 144,613.19 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 232,660 | 136,644 | 232,660 | 136,644 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 726,907 | 630,901 | 726,907 | 630,901 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 213,929 | 121,152 | 213,929 | 121,152 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 393,209 | 300,306 | 393,209 | 300,306 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 403,149 | 310,107 | 403,149 | 310,107 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 517,917 | 424,552 | 5,179.17 | 4,245.52 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 590,766 | 497,401 | 5,907.66 | 4,974.01 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 381,911 | 288,869 | 381,911 | 288,869 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 181,154 | 88,391 | 181,154 | 88,391 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 2,559,364 | 2,463,807 | 79,980.12 | 76,993.97 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 460,852 | 367,821 | 460,852 | 367,821 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 374,821 | 281,794 | 374,821 | 281,794 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 6,398,607 | 6,298,234 | 199,956.47 | 196,819.81 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 746,656 | 650,524 | 746,656 | 650,524 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 2,972,770 | 2,875,533 | 92,899.06 | 89,860.41 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 460,947 | 367,916 | 460,947 | 367,916 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 458,675 | 365,648 | 458,675 | 365,648 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 26,140,018 | 26,039,495 | 2,614.00 | 2,603.95 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 26,039,970 | 25,939,447 | 2,604.00 | 2,593.94 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 3,525,622 | 3,429,489 | 110,175.69 | 107,171.53 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 1,184,251 | 1,087,756 | 1,184,251 | 1,087,756 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 186,381 | 93,482 | 186,381 | 93,482 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 470,412 | 377,385 | 470,412 | 377,385 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 515,659 | 422,632 | 16,114.34 | 13,207.25 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 30,293,858 | 30,193,593 | 3,029.39 | 3,019.36 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 26,140,079 | 26,039,556 | 2,614.01 | 2,603.96 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 30,193,852 | 30,093,587 | 3,019.39 | 3,009.36 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 26,039,944 | 25,939,421 | 2,603.99 | 2,593.94 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 186,390 | 93,491 | 186,390 | 93,491 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 884,096,642 | 882,114,606 | 88,409.66 | 88,211.46 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 21,930,017 | 21,826,745 | 685,313.03 | 682,085.78 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 567,625 | 471,355 | 567,625 | 471,355 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,831,753 | 1,735,507 | 1,831,753 | 1,735,507 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 469,253 | 376,226 | 469,253 | 376,226 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 762,540 | 669,633 | 762,540 | 669,633 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 663,972 | 571,059 | 663,972 | 571,059 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 78,507,342 | 78,406,920 | 7,850.73 | 7,840.69 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 89,691,563 | 89,590,749 | 8,969.16 | 8,959.07 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 477,843 | 384,930 | 477,843 | 384,930 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 181,653 | 88,754 | 181,653 | 88,754 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 5,544,711 | 5,447,887 | 173,272.22 | 170,246.47 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 377,899 | 285,005 | 377,899 | 285,005 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 452,181 | 359,139 | 452,181 | 359,139 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 14,314,223 | 14,211,388 | 447,319.47 | 444,105.88 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 824,014 | 727,762 | 824,014 | 727,762 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 7,905,573 | 7,806,356 | 247,049.16 | 243,948.62 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 377,994 | 285,100 | 377,994 | 285,100 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 536,026 | 442,984 | 536,026 | 442,984 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 265,123,911 | 265,023,023 | 2,651.24 | 2,650.23 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 264,123,376 | 264,022,488 | 2,641.23 | 2,640.22 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,509,836 | 3,413,356 | 109,682.38 | 106,667.38 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 1,152,834 | 1,056,202 | 1,152,834 | 1,056,202 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 186,602 | 93,602 | 186,602 | 93,602 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 390,545 | 297,503 | 390,545 | 297,503 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 595,824 | 502,782 | 18,619.50 | 15,711.94 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 303,899,512 | 303,798,882 | 3,039.00 | 3,037.99 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 265,123,972 | 265,023,084 | 2,651.24 | 2,650.23 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 302,898,326 | 302,797,696 | 3,028.98 | 3,027.98 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 264,123,350 | 264,022,462 | 2,641.23 | 2,640.22 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 186,611 | 93,611 | 186,611 | 93,611 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 9,063,574,744 | 9,044,108,684 | 90,635.75 | 90,441.09 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 45,067,886 | 44,962,920 | 1,408,371.44 | 1,405,091.25 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 543,441 | 447,171 | 543,441 | 447,171 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 2,471,434 | 2,375,169 | 2,471,434 | 2,375,169 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 389,375 | 296,333 | 389,375 | 296,333 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 668,029 | 575,240 | 668,029 | 575,240 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 735,682 | 642,754 | 735,682 | 642,754 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 791,063,602 | 790,963,212 | 7,910.64 | 7,909.63 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 910,220,763 | 910,120,565 | 9,102.21 | 9,101.21 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 477,641 | 384,713 | 477,641 | 384,713 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 181,874 | 88,874 | 181,874 | 88,874 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 2,053,288 | 1,956,760 | 64,165.25 | 61,148.75 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 492,094 | 396,486 | 492,094 | 396,486 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 218,443 | 122,835 | 218,443 | 122,835 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 104,379 | 12,060 | 104,379 | 12,060 |
| rtree | retained | 100 | len | 1 / call | 1 | 104,385 | 12,066 | 104,385 | 12,066 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,946,195 | 3,850,007 | 39,461.95 | 38,500.07 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,714,478 | 1,617,961 | 53,577.44 | 50,561.28 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 217,011 | 121,403 | 217,011 | 121,403 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 217,011 | 121,403 | 217,011 | 121,403 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 110,703 | 15,095 | 110,703 | 15,095 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 110,457 | 14,849 | 110,457 | 14,849 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 217,246 | 121,638 | 217,246 | 121,638 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 123,562 | 31,243 | 123,562 | 31,243 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 110,950 | 18,631 | 110,950 | 18,631 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 390,217 | 297,062 | 3,902.17 | 2,970.62 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 341,527 | 248,372 | 3,415.27 | 2,483.72 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 329,843 | 236,688 | 3,298.43 | 2,366.88 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 898,943 | 805,788 | 8,989.43 | 8,057.88 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 316,737 | 223,458 | 3,167.37 | 2,234.58 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 128,191 | 35,872 | 128,191 | 35,872 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 109,662 | 17,343 | 109,662 | 17,343 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 178,577 | 86,128 | 178,577 | 86,128 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,898,497 | 3,802,094 | 121,828.03 | 118,815.44 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,060,455 | 964,847 | 1,060,455 | 964,847 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,055,455 | 959,847 | 1,055,455 | 959,847 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 104,499 | 12,180 | 104,499 | 12,180 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 104,505 | 12,186 | 104,505 | 12,186 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 937,765,844 | 935,720,473 | 93,776.58 | 93,572.05 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 8,137,720 | 8,035,672 | 254,303.75 | 251,114.75 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 973,207 | 877,599 | 973,207 | 877,599 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 973,207 | 877,599 | 973,207 | 877,599 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 190,712 | 95,104 | 190,712 | 95,104 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 190,466 | 94,858 | 190,466 | 94,858 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 973,087 | 877,479 | 973,087 | 877,479 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 864,716 | 771,565 | 864,716 | 771,565 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 191,410 | 99,095 | 191,410 | 99,095 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 54,038,228 | 53,938,921 | 5,403.82 | 5,393.89 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 47,370,906 | 47,271,971 | 4,737.09 | 4,727.20 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 47,597,622 | 47,497,801 | 4,759.76 | 4,749.78 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 100,363,277 | 100,263,970 | 10,036.33 | 10,026.40 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 45,224,704 | 45,124,335 | 4,522.47 | 4,512.43 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 879,150 | 785,999 | 879,150 | 785,999 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 189,897 | 97,582 | 189,897 | 97,582 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 983,118 | 889,702 | 983,118 | 889,702 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 4,464,008 | 4,367,709 | 139,500.25 | 136,490.91 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,614,287 | 1,518,679 | 1,614,287 | 1,518,679 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,236,252 | 1,140,644 | 1,236,252 | 1,140,644 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 104,499 | 12,180 | 104,499 | 12,180 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 104,505 | 12,186 | 104,505 | 12,186 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 14,846,338,044 | 14,826,295,202 | 148,463.38 | 148,262.95 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 27,371,641 | 27,269,242 | 855,363.78 | 852,163.81 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,922,712 | 2,825,992 | 2,922,712 | 2,825,992 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,922,712 | 2,825,992 | 2,922,712 | 2,825,992 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 190,881 | 95,273 | 190,881 | 95,273 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 190,856 | 95,248 | 190,856 | 95,248 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,921,772 | 2,825,197 | 2,921,772 | 2,825,197 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 868,386 | 775,121 | 868,386 | 775,121 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 191,524 | 99,209 | 191,524 | 99,209 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 525,450,674 | 525,351,683 | 5,254.51 | 5,253.52 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 458,083,426 | 457,984,011 | 4,580.83 | 4,579.84 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 459,044,697 | 458,945,681 | 4,590.45 | 4,589.46 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 961,511,596 | 961,412,605 | 9,615.12 | 9,614.13 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 437,087,821 | 436,988,211 | 4,370.88 | 4,369.88 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,267,712 | 2,174,217 | 2,267,712 | 2,174,217 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 190,035 | 97,720 | 190,035 | 97,720 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 1,085,720 | 992,583 | 1,085,720 | 992,583 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 2,071,672 | 1,974,711 | 64,739.75 | 61,709.72 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 653,720 | 557,668 | 653,720 | 557,668 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 381,865 | 285,813 | 381,865 | 285,813 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 185,434 | 92,785 | 185,434 | 92,785 |
| rtree | stable | 100 | len | 1 / call | 1 | 185,440 | 92,791 | 185,440 | 92,791 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,172,876 | 4,076,250 | 41,728.76 | 40,762.50 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,924,099 | 1,827,138 | 60,128.09 | 57,098.06 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 381,093 | 285,057 | 381,093 | 285,057 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 381,093 | 285,057 | 381,093 | 285,057 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 193,683 | 97,631 | 193,683 | 97,631 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 193,656 | 97,620 | 193,656 | 97,620 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 381,151 | 285,099 | 381,151 | 285,099 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 207,725 | 114,931 | 207,725 | 114,931 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 194,421 | 101,627 | 194,421 | 101,627 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 486,475 | 392,845 | 4,864.75 | 3,928.45 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 439,262 | 345,632 | 4,392.62 | 3,456.32 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 425,836 | 332,206 | 4,258.36 | 3,322.06 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 1,038,076 | 944,446 | 10,380.76 | 9,444.46 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 413,101 | 319,347 | 4,131.01 | 3,193.47 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 212,870 | 120,076 | 212,870 | 120,076 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 193,139 | 100,345 | 193,139 | 100,345 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 267,893 | 175,244 | 267,893 | 175,244 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 4,137,704 | 4,040,937 | 129,303.25 | 126,279.28 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,144,563 | 1,048,511 | 1,144,563 | 1,048,511 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,139,831 | 1,043,779 | 1,139,831 | 1,043,779 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 185,554 | 92,905 | 185,554 | 92,905 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 185,560 | 92,911 | 185,560 | 92,911 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 950,266,114 | 948,212,341 | 95,026.61 | 94,821.23 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 8,425,590 | 8,322,964 | 263,299.69 | 260,092.62 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 1,058,321 | 962,264 | 1,058,321 | 962,264 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 1,058,321 | 962,264 | 1,058,321 | 962,264 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 273,917 | 177,865 | 273,917 | 177,865 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 273,696 | 177,639 | 273,696 | 177,639 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 1,058,318 | 962,266 | 1,058,318 | 962,266 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 876,308 | 782,947 | 876,308 | 782,947 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 274,583 | 181,810 | 274,583 | 181,810 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 55,512,332 | 55,412,815 | 5,551.23 | 5,541.28 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 48,976,264 | 48,877,148 | 4,897.63 | 4,887.71 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 49,071,726 | 48,971,695 | 4,907.17 | 4,897.17 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 105,987,634 | 105,888,117 | 10,598.76 | 10,588.81 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 46,714,382 | 46,613,822 | 4,671.44 | 4,661.38 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 1,051,748 | 958,387 | 1,051,748 | 958,387 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 273,061 | 180,288 | 273,061 | 180,288 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 917,146 | 823,283 | 917,146 | 823,283 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 4,689,876 | 4,593,109 | 146,558.62 | 143,534.66 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,775,983 | 1,679,931 | 1,775,983 | 1,679,931 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,320,433 | 1,224,381 | 1,320,433 | 1,224,381 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 185,554 | 92,905 | 185,554 | 92,905 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 185,560 | 92,911 | 185,560 | 92,911 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 14,952,665,705 | 14,932,517,676 | 149,526.66 | 149,325.18 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 27,888,473 | 27,785,559 | 871,514.78 | 868,298.72 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 3,176,898 | 3,079,621 | 3,176,898 | 3,079,621 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 3,176,898 | 3,079,621 | 3,176,898 | 3,079,621 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 274,086 | 178,034 | 274,086 | 178,034 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 274,086 | 178,029 | 274,086 | 178,029 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 3,176,618 | 3,079,480 | 3,176,618 | 3,079,480 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 959,120 | 865,655 | 959,120 | 865,655 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 274,697 | 181,924 | 274,697 | 181,924 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 538,868,277 | 538,769,095 | 5,388.68 | 5,387.69 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 472,794,261 | 472,694,636 | 4,727.94 | 4,726.95 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 472,462,298 | 472,363,093 | 4,724.62 | 4,723.63 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 1,016,452,352 | 1,016,353,170 | 10,164.52 | 10,163.53 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 450,668,918 | 450,569,098 | 4,506.69 | 4,505.69 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 2,531,866 | 2,438,161 | 2,531,866 | 2,438,161 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 273,199 | 180,426 | 273,199 | 180,426 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 1,180,104 | 1,086,509 | 1,180,104 | 1,086,509 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 122,314 | 29,995 | 122,314 | 29,995 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 191,932 | 99,613 | 1,919.32 | 996.13 |
| set | retained | 100 | any-first | 1 / keys | 1 | 122,296 | 29,977 | 122,296 | 29,977 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 191,912 | 99,593 | 1,919.12 | 995.93 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 8,302,017 | 8,206,531 | 83,020.17 | 82,065.31 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 3,490,553 | 3,395,067 | 109,079.78 | 106,095.84 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 102,660 | 7,174 | 102,660 | 7,174 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 345,601 | 253,282 | 10,800.03 | 7,915.06 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 425,490 | 333,171 | 13,296.56 | 10,411.59 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 5,957,844 | 5,859,493 | 59,578.44 | 58,594.93 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,782,234 | 5,685,788 | 57,822.34 | 56,857.88 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 3,180,444 | 3,082,000 | 31,804.44 | 30,820 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,720,057 | 3,623,756 | 37,200.57 | 36,237.56 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,455,524 | 1,360,183 | 45,485.12 | 42,505.72 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 2,118,237 | 2,022,896 | 66,194.91 | 63,215.50 |
| set | retained | 100 | find-first | 1 / keys | 1 | 122,262 | 29,943 | 122,262 | 29,943 |
| set | retained | 100 | find-last | 100 / keys | 1 | 191,594 | 99,275 | 1,915.94 | 992.75 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 191,681 | 99,362 | 1,916.81 | 993.62 |
| set | retained | 100 | first | 1 / call | 1 | 122,663 | 30,344 | 122,663 | 30,344 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 190,916 | 98,597 | 1,909.16 | 985.97 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 191,607 | 99,288 | 1,916.07 | 992.88 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 5,484,791 | 5,387,406 | 54,847.91 | 53,874.06 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 344,602 | 252,283 | 10,768.81 | 7,883.84 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 424,235 | 331,916 | 13,257.34 | 10,372.38 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,437,566 | 1,342,111 | 44,923.94 | 41,940.97 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 2,101,378 | 2,005,923 | 65,668.06 | 62,685.09 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 228,013 | 132,527 | 228,013 | 132,527 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 3,250,440 | 3,151,975 | 32,504.40 | 31,519.75 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,767,498 | 3,671,197 | 37,674.98 | 36,711.97 |
| set | retained | 100 | is-empty | 1 / call | 1 | 104,375 | 12,056 | 104,375 | 12,056 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 137,217 | 44,898 | 5,488.68 | 1,795.92 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 192,794 | 100,475 | 1,927.94 | 1,004.75 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 139,973 | 47,654 | 4,374.16 | 1,489.19 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 146,965 | 54,646 | 4,592.66 | 1,707.69 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 198,420 | 106,101 | 1,984.20 | 1,061.01 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 142,967 | 50,648 | 4,467.72 | 1,582.75 |
| set | retained | 100 | last | 1 / call | 1 | 127,161 | 34,842 | 127,161 | 34,842 |
| set | retained | 100 | len | 1 / call | 1 | 104,384 | 12,065 | 104,384 | 12,065 |
| set | retained | 100 | new-empty | 1 / call | 1 | 430,898 | 333,527 | 430,898 | 333,527 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 3,471,516 | 3,376,030 | 108,484.88 | 105,500.94 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 3,493,178 | 3,397,692 | 109,161.81 | 106,177.88 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,959,602 | 4,864,312 | 49,596.02 | 48,643.12 |
| set | retained | 100 | range-empty | 1 / call | 1 | 122,699 | 30,380 | 122,699 | 30,380 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 156,377 | 64,058 | 4,886.78 | 2,001.81 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 161,150 | 68,831 | 5,035.94 | 2,150.97 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 155,952 | 63,633 | 4,873.50 | 1,988.53 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 161,384 | 69,065 | 5,043.25 | 2,158.28 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 99,628 | 7,309 | 99,628 | 7,309 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 842,486 | 747,031 | 26,327.69 | 23,344.72 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 3,511,026 | 3,415,571 | 109,719.56 | 106,736.59 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 5,405,695 | 5,310,209 | 54,056.95 | 53,102.09 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 841,920 | 746,465 | 26,310 | 23,327.03 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 3,514,428 | 3,418,973 | 109,825.88 | 106,842.91 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,455,360 | 1,360,019 | 45,480 | 42,500.59 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 2,118,524 | 2,023,183 | 66,203.88 | 63,224.47 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 268,869 | 176,550 | 2,688.69 | 1,765.50 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 139,170 | 46,851 | 4,349.06 | 1,464.09 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 141,575 | 49,256 | 4,424.22 | 1,539.25 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 9,130,956 | 9,031,957 | 91,309.56 | 90,319.57 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 11,236,985 | 11,044,268 | 56,184.93 | 55,221.34 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 206,442 | 114,123 | 206,442 | 114,123 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 11,269,637 | 11,170,509 | 1,126.96 | 1,117.05 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 206,424 | 114,105 | 206,424 | 114,105 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 11,269,617 | 11,170,489 | 1,126.96 | 1,117.05 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 2,401,374,859 | 2,400,420,010 | 240,137.49 | 240,042.00 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 8,740,845 | 8,645,359 | 273,151.41 | 270,167.47 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 102,780 | 7,294 | 102,780 | 7,294 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 585,313 | 493,112 | 18,291.03 | 15,409.75 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 852,564 | 760,363 | 26,642.62 | 23,761.34 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 817,076,609 | 816,971,912 | 81,707.66 | 81,697.19 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 761,056,746 | 760,031,501 | 76,105.67 | 76,003.15 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 407,523,152 | 407,417,223 | 40,752.32 | 40,741.72 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 526,580,614 | 525,556,892 | 52,658.06 | 52,555.69 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,810,064 | 1,714,578 | 56,564.50 | 53,580.56 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,770,873 | 2,675,387 | 86,589.78 | 83,605.84 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 206,390 | 114,071 | 206,390 | 114,071 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 11,249,499 | 11,150,371 | 1,124.95 | 1,115.04 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 11,249,586 | 11,150,458 | 1,124.96 | 1,115.05 |
| set | retained | 10,000 | first | 1 / call | 1 | 206,791 | 114,472 | 206,791 | 114,472 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 11,238,801 | 11,139,673 | 1,123.88 | 1,113.97 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 11,298,892 | 11,199,764 | 1,129.89 | 1,119.98 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 790,186,931 | 790,081,492 | 79,018.69 | 79,008.15 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 584,442 | 492,241 | 18,263.81 | 15,382.53 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 851,437 | 759,236 | 26,607.41 | 23,726.12 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,813,643 | 1,718,302 | 56,676.34 | 53,696.94 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,762,112 | 2,666,771 | 86,316 | 83,336.59 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 564,260 | 468,774 | 564,260 | 468,774 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 410,616,680 | 410,512,021 | 41,061.67 | 41,051.20 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 529,768,502 | 528,761,511 | 52,976.85 | 52,876.15 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 104,495 | 12,176 | 104,495 | 12,176 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 481,567 | 389,248 | 15,048.97 | 12,164 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 11,359,479 | 11,260,351 | 1,135.95 | 1,126.04 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 304,987 | 212,668 | 9,530.84 | 6,645.88 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 537,432 | 445,113 | 16,794.75 | 13,909.78 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 11,618,382 | 11,519,923 | 1,161.84 | 1,151.99 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 522,488 | 430,169 | 16,327.75 | 13,442.78 |
| set | retained | 10,000 | last | 1 / call | 1 | 423,266 | 330,947 | 423,266 | 330,947 |
| set | retained | 10,000 | len | 1 / call | 1 | 104,504 | 12,185 | 104,504 | 12,185 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 430,898 | 333,527 | 430,898 | 333,527 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 8,731,093 | 8,635,607 | 272,846.66 | 269,862.72 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 8,270,909 | 8,175,423 | 258,465.91 | 255,481.97 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 683,847,430 | 681,819,530 | 68,384.74 | 68,181.95 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 372,171 | 279,852 | 372,171 | 279,852 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 481,290 | 388,971 | 15,040.31 | 12,155.34 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 534,172 | 441,870 | 16,692.88 | 13,808.44 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 480,445 | 388,158 | 15,013.91 | 12,129.94 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 533,671 | 441,384 | 16,677.22 | 13,793.25 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 99,628 | 7,309 | 99,628 | 7,309 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 2,912,441 | 2,817,100 | 91,013.78 | 88,034.38 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 8,760,008 | 8,664,667 | 273,750.25 | 270,770.84 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 1,474,637,369 | 1,473,662,595 | 147,463.74 | 147,366.26 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 2,911,907 | 2,816,566 | 90,997.09 | 88,017.69 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 8,763,442 | 8,668,101 | 273,857.56 | 270,878.16 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,850,115 | 1,754,629 | 57,816.09 | 54,832.16 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,787,176 | 2,691,690 | 87,099.25 | 84,115.31 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 18,989,254 | 18,890,126 | 1,898.93 | 1,889.01 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 304,184 | 211,865 | 9,505.75 | 6,620.78 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 521,317 | 428,998 | 16,291.16 | 13,406.19 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 1,239,335,338 | 1,239,229,753 | 123,933.53 | 123,922.98 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,436,521,984 | 1,434,460,185 | 71,826.10 | 71,723.01 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 209,639 | 117,320 | 209,639 | 117,320 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 104,668,918 | 104,570,219 | 1,046.69 | 1,045.70 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 209,621 | 117,302 | 209,621 | 117,302 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 104,668,898 | 104,570,199 | 1,046.69 | 1,045.70 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 29,400,610,409 | 29,391,252,792 | 294,006.10 | 293,912.53 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 12,779,275 | 12,683,789 | 399,352.34 | 396,368.41 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 102,780 | 7,294 | 102,780 | 7,294 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 624,842 | 532,641 | 19,526.31 | 16,645.03 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 846,281 | 754,080 | 26,446.28 | 23,565 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 8,316,593,836 | 8,316,489,406 | 83,165.94 | 83,164.89 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 7,918,494,482 | 7,908,414,913 | 79,184.94 | 79,084.15 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 4,233,790,847 | 4,233,685,662 | 42,337.91 | 42,336.86 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 5,613,616,396 | 5,603,560,881 | 56,136.16 | 56,035.61 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,031,003 | 1,935,517 | 63,468.84 | 60,484.91 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,849,229 | 2,753,743 | 89,038.41 | 86,054.47 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 209,587 | 117,268 | 209,587 | 117,268 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 104,468,780 | 104,370,081 | 1,044.69 | 1,043.70 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 104,468,867 | 104,370,168 | 1,044.69 | 1,043.70 |
| set | retained | 100,000 | first | 1 / call | 1 | 209,988 | 117,669 | 209,988 | 117,669 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 104,368,082 | 104,269,383 | 1,043.68 | 1,042.69 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 104,968,173 | 104,869,474 | 1,049.68 | 1,048.69 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 8,157,983,528 | 8,157,878,089 | 81,579.84 | 81,578.78 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 623,971 | 531,770 | 19,499.09 | 16,617.81 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 845,154 | 752,953 | 26,411.06 | 23,529.78 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,036,172 | 1,940,831 | 63,630.38 | 60,650.97 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,847,005 | 2,751,664 | 88,968.91 | 85,989.50 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 564,227 | 468,741 | 564,227 | 468,741 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 4,249,800,078 | 4,249,694,762 | 42,498.00 | 42,496.95 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 5,690,567,549 | 5,680,703,673 | 56,905.68 | 56,807.04 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 104,495 | 12,176 | 104,495 | 12,176 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 557,545 | 465,226 | 17,423.28 | 14,538.31 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 105,568,760 | 105,470,061 | 1,055.69 | 1,054.70 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 308,594 | 216,275 | 9,643.56 | 6,758.59 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 572,724 | 480,405 | 17,897.62 | 15,012.66 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 110,860,665 | 110,760,689 | 1,108.61 | 1,107.61 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 576,327 | 484,008 | 18,010.22 | 15,125.25 |
| set | retained | 100,000 | last | 1 / call | 1 | 473,747 | 381,428 | 473,747 | 381,428 |
| set | retained | 100,000 | len | 1 / call | 1 | 104,504 | 12,185 | 104,504 | 12,185 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 430,898 | 333,527 | 430,898 | 333,527 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 12,799,283 | 12,703,797 | 399,977.59 | 396,993.66 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 12,942,696 | 12,847,210 | 404,459.25 | 401,475.31 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 8,483,213,024 | 8,463,197,607 | 84,832.13 | 84,631.98 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 372,144 | 279,825 | 372,144 | 279,825 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 565,415 | 473,096 | 17,669.22 | 14,784.25 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 667,491 | 575,189 | 20,859.09 | 17,974.66 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 564,636 | 472,334 | 17,644.88 | 14,760.44 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 666,990 | 574,703 | 20,843.44 | 17,959.47 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 99,628 | 7,309 | 99,628 | 7,309 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 4,495,811 | 4,400,470 | 140,494.09 | 137,514.69 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 12,775,429 | 12,680,088 | 399,232.16 | 396,252.75 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 18,042,104,635 | 18,032,548,541 | 180,421.05 | 180,325.49 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 4,495,277 | 4,399,936 | 140,477.41 | 137,498 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 12,778,863 | 12,683,522 | 399,339.47 | 396,360.06 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,074,446 | 1,978,960 | 64,826.44 | 61,842.50 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,878,580 | 2,783,094 | 89,955.62 | 86,971.69 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 181,868,535 | 181,769,836 | 1,818.69 | 1,817.70 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 307,791 | 215,472 | 9,618.47 | 6,733.50 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 575,156 | 482,837 | 17,973.62 | 15,088.66 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 12,694,636,668 | 12,694,531,211 | 126,946.37 | 126,945.31 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 14,679,949,428 | 14,659,727,387 | 73,399.75 | 73,298.64 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 211,914 | 119,137 | 211,914 | 119,137 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 284,451 | 191,674 | 2,844.51 | 1,916.74 |
| set | stable | 100 | any-first | 1 / keys | 1 | 211,896 | 119,119 | 211,896 | 119,119 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 284,431 | 191,654 | 2,844.31 | 1,916.54 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 9,251,100 | 9,155,167 | 92,511 | 91,551.67 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 4,006,267 | 3,910,334 | 125,195.84 | 122,197.94 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 183,715 | 87,899 | 183,715 | 87,899 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 656,142 | 563,365 | 20,504.44 | 17,605.16 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 736,193 | 643,416 | 23,006.03 | 20,106.75 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 6,435,836 | 6,337,303 | 64,358.36 | 63,373.03 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 6,257,562 | 6,160,923 | 62,575.62 | 61,609.23 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 3,491,994 | 3,393,357 | 34,919.94 | 33,933.57 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,748,968 | 4,652,457 | 47,489.68 | 46,524.57 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,843,078 | 1,747,279 | 57,596.19 | 54,602.47 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,342,571 | 2,246,772 | 73,205.34 | 70,211.62 |
| set | stable | 100 | find-first | 1 / keys | 1 | 211,862 | 119,085 | 211,862 | 119,085 |
| set | stable | 100 | find-last | 100 / keys | 1 | 284,113 | 191,336 | 2,841.13 | 1,913.36 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 284,200 | 191,423 | 2,842 | 1,914.23 |
| set | stable | 100 | first | 1 / call | 1 | 212,263 | 119,486 | 212,263 | 119,486 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 283,435 | 190,658 | 2,834.35 | 1,906.58 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 284,126 | 191,349 | 2,841.26 | 1,913.49 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,952,174 | 5,854,342 | 59,521.74 | 58,543.42 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 655,143 | 562,366 | 20,473.22 | 17,573.94 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 734,938 | 642,161 | 22,966.81 | 20,067.53 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,825,120 | 1,729,207 | 57,035 | 54,037.72 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,325,712 | 2,229,799 | 72,678.50 | 69,681.22 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 397,509 | 301,576 | 397,509 | 301,576 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 3,561,979 | 3,463,332 | 35,619.79 | 34,633.32 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 4,785,590 | 4,689,079 | 47,855.90 | 46,890.79 |
| set | stable | 100 | is-empty | 1 / call | 1 | 185,430 | 92,781 | 185,430 | 92,781 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 227,446 | 134,669 | 9,097.84 | 5,386.76 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 285,313 | 192,536 | 2,853.13 | 1,925.36 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 230,202 | 137,425 | 7,193.81 | 4,294.53 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 237,194 | 144,417 | 7,412.31 | 4,513.03 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 290,133 | 197,356 | 2,901.33 | 1,973.56 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 233,196 | 140,419 | 7,287.38 | 4,388.09 |
| set | stable | 100 | last | 1 / call | 1 | 216,761 | 123,984 | 216,761 | 123,984 |
| set | stable | 100 | len | 1 / call | 1 | 185,439 | 92,790 | 185,439 | 92,790 |
| set | stable | 100 | new-empty | 1 / call | 1 | 585,688 | 487,987 | 585,688 | 487,987 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 3,987,230 | 3,891,297 | 124,600.94 | 121,603.03 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 4,014,403 | 3,918,470 | 125,450.09 | 122,452.19 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,603,302 | 5,507,554 | 56,033.02 | 55,075.54 |
| set | stable | 100 | range-empty | 1 / call | 1 | 212,299 | 119,522 | 212,299 | 119,522 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 247,235 | 154,458 | 7,726.09 | 4,826.81 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 252,008 | 159,231 | 7,875.25 | 4,975.97 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 246,810 | 154,033 | 7,712.81 | 4,813.53 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 252,242 | 159,465 | 7,882.56 | 4,983.28 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 180,683 | 88,034 | 180,683 | 88,034 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,153,178 | 1,057,265 | 36,036.81 | 33,039.53 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 4,026,751 | 3,930,838 | 125,835.97 | 122,838.69 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 6,146,033 | 6,050,100 | 61,460.33 | 60,501 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,152,612 | 1,056,699 | 36,019.12 | 33,021.84 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 4,030,153 | 3,934,240 | 125,942.28 | 122,945 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,842,914 | 1,747,115 | 57,591.06 | 54,597.34 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,342,858 | 2,247,059 | 73,214.31 | 70,220.59 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 361,388 | 268,611 | 3,613.88 | 2,686.11 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 229,399 | 136,622 | 7,168.72 | 4,269.44 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 231,804 | 139,027 | 7,243.88 | 4,344.59 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 10,150,233 | 10,051,052 | 101,502.33 | 100,510.52 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 12,781,769 | 12,588,649 | 63,908.85 | 62,943.25 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 299,375 | 206,598 | 299,375 | 206,598 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 11,636,324 | 11,537,002 | 1,163.63 | 1,153.70 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 299,357 | 206,580 | 299,357 | 206,580 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 11,636,304 | 11,536,982 | 1,163.63 | 1,153.70 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 2,562,423,548 | 2,561,464,218 | 256,242.35 | 256,146.42 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 9,479,104 | 9,383,171 | 296,222 | 293,224.09 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 183,835 | 88,019 | 183,835 | 88,019 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 1,007,521 | 914,862 | 31,485.03 | 28,589.44 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,274,934 | 1,182,275 | 39,841.69 | 36,946.09 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 915,797,277 | 915,692,423 | 91,579.73 | 91,569.24 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 862,262,868 | 861,234,636 | 86,226.29 | 86,123.46 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 453,567,577 | 453,461,460 | 45,356.76 | 45,346.15 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 680,865,733 | 679,839,740 | 68,086.57 | 67,983.97 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,309,285 | 2,213,352 | 72,165.16 | 69,167.25 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 3,271,828 | 3,175,895 | 102,244.62 | 99,246.72 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 299,323 | 206,546 | 299,323 | 206,546 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 11,616,186 | 11,516,864 | 1,161.62 | 1,151.69 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 11,616,273 | 11,516,951 | 1,161.63 | 1,151.70 |
| set | stable | 10,000 | first | 1 / call | 1 | 299,724 | 206,947 | 299,724 | 206,947 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 11,605,488 | 11,506,166 | 1,160.55 | 1,150.62 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 11,665,579 | 11,566,257 | 1,166.56 | 1,156.63 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 888,647,014 | 888,541,382 | 88,864.70 | 88,854.14 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 1,006,650 | 913,991 | 31,457.81 | 28,562.22 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,273,807 | 1,181,148 | 39,806.47 | 36,910.88 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,312,875 | 2,217,076 | 72,277.34 | 69,283.62 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 3,263,078 | 3,167,279 | 101,971.19 | 98,977.47 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 657,089 | 561,156 | 657,089 | 561,156 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 456,649,809 | 456,544,962 | 45,664.98 | 45,654.50 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 683,960,300 | 682,951,513 | 68,396.03 | 68,295.15 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 185,550 | 92,901 | 185,550 | 92,901 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 575,758 | 482,981 | 17,992.44 | 15,093.16 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 11,726,166 | 11,626,844 | 1,172.62 | 1,162.68 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 398,549 | 305,772 | 12,454.66 | 9,555.38 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 631,623 | 538,846 | 19,738.22 | 16,838.94 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 12,009,360 | 11,910,729 | 1,200.94 | 1,191.07 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 616,050 | 523,273 | 19,251.56 | 16,352.28 |
| set | stable | 10,000 | last | 1 / call | 1 | 516,199 | 423,422 | 516,199 | 423,422 |
| set | stable | 10,000 | len | 1 / call | 1 | 185,559 | 92,910 | 185,559 | 92,910 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 585,909 | 488,107 | 585,909 | 488,107 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 9,469,352 | 9,373,419 | 295,917.25 | 292,919.34 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 9,010,705 | 8,914,772 | 281,584.53 | 278,586.62 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 781,295,213 | 779,263,071 | 78,129.52 | 77,926.31 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 465,104 | 372,327 | 465,104 | 372,327 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 575,481 | 482,704 | 17,983.78 | 15,084.50 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 628,363 | 535,603 | 19,636.34 | 16,737.59 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 574,636 | 481,891 | 17,957.38 | 15,059.09 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 627,862 | 535,117 | 19,620.69 | 16,722.41 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 180,683 | 88,034 | 180,683 | 88,034 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 3,334,811 | 3,239,012 | 104,212.84 | 101,219.12 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 9,498,278 | 9,402,479 | 296,821.19 | 293,827.47 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 1,569,032,848 | 1,568,056,069 | 156,903.28 | 156,805.61 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 3,334,277 | 3,238,478 | 104,196.16 | 101,202.44 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 9,501,712 | 9,405,913 | 296,928.50 | 293,934.78 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,349,336 | 2,253,403 | 73,416.75 | 70,418.84 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 3,288,131 | 3,192,198 | 102,754.09 | 99,756.19 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 19,355,941 | 19,256,619 | 1,935.59 | 1,925.66 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 397,746 | 304,969 | 12,429.56 | 9,530.28 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 614,879 | 522,102 | 19,214.97 | 16,315.69 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 1,390,974,673 | 1,390,868,944 | 139,097.47 | 139,086.89 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,646,838,121 | 1,644,771,418 | 82,341.91 | 82,238.57 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 302,572 | 209,795 | 302,572 | 209,795 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 107,550,585 | 107,451,680 | 1,075.51 | 1,074.52 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 302,554 | 209,777 | 302,554 | 209,777 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 107,550,565 | 107,451,660 | 1,075.51 | 1,074.52 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 31,192,417,799 | 31,183,016,365 | 311,924.18 | 311,830.16 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 13,518,112 | 13,422,179 | 422,441 | 419,443.09 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 183,835 | 88,019 | 183,835 | 88,019 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,047,050 | 954,391 | 32,720.31 | 29,824.72 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,268,651 | 1,175,992 | 39,645.34 | 36,749.75 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 9,367,100,287 | 9,366,995,682 | 93,671.00 | 93,669.96 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 8,992,740,772 | 8,982,633,793 | 89,927.41 | 89,826.34 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 4,758,826,183 | 4,758,720,784 | 47,588.26 | 47,587.21 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 7,217,952,501 | 7,207,871,920 | 72,179.53 | 72,078.72 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,530,224 | 2,434,291 | 79,069.50 | 76,071.59 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 3,350,184 | 3,254,251 | 104,693.25 | 101,695.34 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 302,520 | 209,743 | 302,520 | 209,743 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 107,350,447 | 107,251,542 | 1,073.50 | 1,072.52 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 107,350,534 | 107,251,629 | 1,073.51 | 1,072.52 |
| set | stable | 100,000 | first | 1 / call | 1 | 302,921 | 210,144 | 302,921 | 210,144 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 107,249,749 | 107,150,844 | 1,072.50 | 1,071.51 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 107,849,840 | 107,750,935 | 1,078.50 | 1,077.51 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 9,205,911,094 | 9,205,805,462 | 92,059.11 | 92,058.05 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,046,179 | 953,520 | 32,693.09 | 29,797.50 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,267,524 | 1,174,865 | 39,610.12 | 36,714.53 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,535,404 | 2,439,605 | 79,231.38 | 76,237.66 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 3,347,971 | 3,252,172 | 104,624.09 | 101,630.38 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 657,056 | 561,123 | 657,056 | 561,123 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 4,774,428,337 | 4,774,322,818 | 47,744.28 | 47,743.23 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 7,297,531,516 | 7,287,645,653 | 72,975.32 | 72,876.46 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 185,550 | 92,901 | 185,550 | 92,901 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 651,736 | 558,959 | 20,366.75 | 17,467.47 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 108,450,427 | 108,351,522 | 1,084.50 | 1,083.52 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 402,156 | 309,379 | 12,567.38 | 9,668.09 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 666,286 | 573,509 | 20,821.44 | 17,922.16 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 114,008,033 | 113,907,847 | 1,140.08 | 1,139.08 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 669,889 | 577,112 | 20,934.03 | 18,034.75 |
| set | stable | 100,000 | last | 1 / call | 1 | 566,680 | 473,903 | 566,680 | 473,903 |
| set | stable | 100,000 | len | 1 / call | 1 | 185,559 | 92,910 | 185,559 | 92,910 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 585,909 | 488,107 | 585,909 | 488,107 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 13,538,120 | 13,442,187 | 423,066.25 | 420,068.34 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 13,684,167 | 13,588,234 | 427,630.22 | 424,632.31 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 9,532,505,410 | 9,512,449,622 | 95,325.05 | 95,124.50 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 465,077 | 372,300 | 465,077 | 372,300 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 659,606 | 566,829 | 20,612.69 | 17,713.41 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 761,682 | 668,922 | 23,802.56 | 20,903.81 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 658,827 | 566,067 | 20,588.34 | 17,689.59 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 761,181 | 668,436 | 23,786.91 | 20,888.62 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 180,683 | 88,034 | 180,683 | 88,034 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 4,918,181 | 4,822,382 | 153,693.16 | 150,699.44 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 13,514,277 | 13,418,478 | 422,321.16 | 419,327.44 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 18,983,383,562 | 18,973,807,805 | 189,833.84 | 189,738.08 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 4,917,647 | 4,821,848 | 153,676.47 | 150,682.75 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 13,517,711 | 13,421,912 | 422,428.47 | 419,434.75 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,573,667 | 2,477,734 | 80,427.09 | 77,429.19 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 3,379,535 | 3,283,602 | 105,610.47 | 102,612.56 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 184,750,202 | 184,651,297 | 1,847.50 | 1,846.51 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 401,353 | 308,576 | 12,542.28 | 9,643 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 668,718 | 575,941 | 20,897.44 | 17,998.16 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 14,323,506,266 | 14,323,400,595 | 143,235.06 | 143,234.01 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 16,900,730,182 | 16,880,461,471 | 84,503.65 | 84,402.31 |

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
| map | retained | 100 | all_false_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | all_true_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | any_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | any_miss_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 20,224 (-11,776) |
| map | retained | 100 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 28,928 (-3,072) |
| map | retained | 100 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | copied | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 46,336 (14,336) |
| map | retained | 100 | copy_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,512 → 46,336 (13,824) |
| map | retained | 100 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_new32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 35,072 (3,072) |
| map | retained | 100 | filter_map_half | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 41,728 (9,728) |
| map | retained | 100 | filter_map_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,512 → 41,728 (9,216) |
| map | retained | 100 | find_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_miss_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | fold | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | for_each | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | from_iter | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 44,800 (12,800) |
| map | retained | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | insert_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | new | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,512 (512) |
| map | retained | 100 | pop_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | pop_last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,712 → 32,000 (12,288) |
| map | retained | 100 | put_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | put_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 28,928 (-3,072) |
| map | retained | 100 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 30,464 (-1,536) |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | storage | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | swap_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 35,072 (3,072) |
| map | retained | 100 | try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 10,000 | all_false_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | all_true_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | any_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | any_miss_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 20,224 (-730,624) |
| map | retained | 10,000 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 749,312 (-1,536) |
| map | retained | 10,000 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | copied | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,751,296 (1,000,448) |
| map | retained | 10,000 | copy_into_all_bounded1024 | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 751,360 → 1,751,296 (999,936) |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | extend_new32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 753,920 (3,072) |
| map | retained | 10,000 | filter_map_half | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,251,584 (500,736) |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 751,360 → 1,251,584 (500,224) |
| map | retained | 10,000 | find_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | find_miss_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | fold | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | for_each | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | from_iter | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 750,848 → 1,747,200 (996,352) |
| map | retained | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | insert_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | new | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 751,360 (512) |
| map | retained | 10,000 | pop_first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | pop_last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 19,712 → 750,848 (731,136) |
| map | retained | 10,000 | put_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | put_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 445,184 (-305,664) |
| map | retained | 10,000 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | storage | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | swap_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_hit_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | take_miss_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 753,920 (3,072) |
| map | retained | 10,000 | try_fold_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 10,000 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 750,848 → 750,848 (0) |
| map | retained | 100,000 | all_false_first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | all_true_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | any_first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | any_miss_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | clear_all_bounded1024 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 20,224 (-7,088,640) |
| map | retained | 100,000 | clear_budget32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,105,792 (-3,072) |
| map | retained | 100,000 | collect_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | contains_key_hit | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | contains_key_miss | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | copied | 24,707,072 → 35,192,832 (10,485,760) | 65,536 → 65,536 (0) | 7,108,864 → 17,105,664 (9,996,800) |
| map | retained | 100,000 | copy_into_all_bounded1024 | 24,707,072 → 35,192,832 (10,485,760) | 65,536 → 65,536 (0) | 7,109,376 → 17,105,664 (9,996,288) |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | cursor_values_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | edit_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | edit_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_existing32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_mixed32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_new32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | retained | 100,000 | filter_map_half | 24,707,072 → 29,949,952 (5,242,880) | 65,536 → 65,536 (0) | 7,108,864 → 12,109,056 (5,000,192) |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 24,707,072 → 29,949,952 (5,242,880) | 65,536 → 65,536 (0) | 7,109,376 → 12,109,056 (4,999,680) |
| map | retained | 100,000 | find_first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_last | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_middle | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_miss_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | fold | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | for_each | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | from_iter | 24,707,072 → 35,192,832 (10,485,760) | 65,536 → 65,536 (0) | 7,108,864 → 17,105,664 (9,996,800) |
| map | retained | 100,000 | get_hit_batch32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_key_value_hit | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_key_value_miss | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | insert_existing_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | insert_new_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | is_empty | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_from_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_range_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_rev_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_rev_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | last | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | len | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | new | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,109,376 (512) |
| map | retained | 100,000 | pop_first | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | pop_last | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | populate | 18,415,616 → 24,707,072 (6,291,456) | 65,536 → 65,536 (0) | 19,712 → 7,108,864 (7,089,152) |
| map | retained | 100,000 | put_existing_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | put_new_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | range_rev_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | range_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_keys_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_page_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | remove_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | remove_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | replace_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | replace_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | retain_all_bounded1024 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 4,246,272 (-2,862,592) |
| map | retained | 100,000 | retain_budget32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,107,328 (-1,536) |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | storage | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | swap_existing_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | swap_new_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_entry_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_entry_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_hit_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_miss_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_extend_new32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | retained | 100,000 | try_fold_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_fold_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_next_key_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | upsert_existing_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | upsert_new_single | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_full | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_prefix32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_try_next_seek75_page32 | 24,707,072 → 24,707,072 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100 | all_false_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | all_true_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | any_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | any_miss_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 20,224 (-11,776) |
| map | stable | 100 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 28,928 (-3,072) |
| map | stable | 100 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | copied | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 46,336 (14,336) |
| map | stable | 100 | copy_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,512 → 46,336 (13,824) |
| map | stable | 100 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_new32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 35,072 (3,072) |
| map | stable | 100 | filter_map_half | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 41,728 (9,728) |
| map | stable | 100 | filter_map_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,512 → 41,728 (9,216) |
| map | stable | 100 | find_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_miss_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | fold | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | for_each | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | from_iter | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 44,800 (12,800) |
| map | stable | 100 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | insert_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | new | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,512 (512) |
| map | stable | 100 | pop_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | pop_last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,712 → 32,000 (12,288) |
| map | stable | 100 | put_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | put_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 28,928 (-3,072) |
| map | stable | 100 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 30,464 (-1,536) |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | storage | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | swap_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 35,072 (3,072) |
| map | stable | 100 | try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,000 → 32,000 (0) |
| map | stable | 10,000 | all_false_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | all_true_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | any_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | any_miss_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 20,224 (-730,624) |
| map | stable | 10,000 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 749,312 (-1,536) |
| map | stable | 10,000 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | copied | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 750,848 → 1,751,296 (1,000,448) |
| map | stable | 10,000 | copy_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 751,360 → 1,751,296 (999,936) |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | extend_new32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 753,920 (3,072) |
| map | stable | 10,000 | filter_map_half | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 750,848 → 1,251,584 (500,736) |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 751,360 → 1,251,584 (500,224) |
| map | stable | 10,000 | find_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | find_miss_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | fold | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | for_each | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | from_iter | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 750,848 → 1,747,200 (996,352) |
| map | stable | 10,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | insert_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | is_empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | new | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 751,360 (512) |
| map | stable | 10,000 | pop_first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | pop_last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 19,712 → 750,848 (731,136) |
| map | stable | 10,000 | put_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | put_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 445,184 (-305,664) |
| map | stable | 10,000 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | storage | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | swap_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_hit_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | take_miss_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 753,920 (3,072) |
| map | stable | 10,000 | try_fold_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 10,000 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 750,848 → 750,848 (0) |
| map | stable | 100,000 | all_false_first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | all_true_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | any_first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | any_miss_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | clear_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 20,224 (-7,088,640) |
| map | stable | 100,000 | clear_budget32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,105,792 (-3,072) |
| map | stable | 100,000 | collect_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | contains_key_hit | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | contains_key_miss | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | copied | 18,415,616 → 18,415,616 (0) | 7,929,856 → 18,415,616 (10,485,760) | 7,108,864 → 17,105,664 (9,996,800) |
| map | stable | 100,000 | copy_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 18,415,616 (10,485,760) | 7,109,376 → 17,105,664 (9,996,288) |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | edit_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | edit_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_existing32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_mixed32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_new32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | stable | 100,000 | filter_map_half | 18,415,616 → 18,415,616 (0) | 7,929,856 → 13,172,736 (5,242,880) | 7,108,864 → 12,109,056 (5,000,192) |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 13,172,736 (5,242,880) | 7,109,376 → 12,109,056 (4,999,680) |
| map | stable | 100,000 | find_first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_last | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_middle | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_miss_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | fold | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | for_each | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | from_iter | 18,415,616 → 18,415,616 (0) | 7,929,856 → 18,415,616 (10,485,760) | 7,108,864 → 17,105,664 (9,996,800) |
| map | stable | 100,000 | get_hit_batch32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_key_value_hit | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_key_value_miss | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | insert_existing_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | insert_new_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | is_empty | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_rev_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_rev_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | last | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | new | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,109,376 (512) |
| map | stable | 100,000 | pop_first | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | pop_last | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 7,929,856 (6,291,456) | 19,712 → 7,108,864 (7,089,152) |
| map | stable | 100,000 | put_existing_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | put_new_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | range_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | range_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_page_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | remove_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | remove_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | replace_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | replace_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | retain_all_bounded1024 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 4,246,272 (-2,862,592) |
| map | stable | 100,000 | retain_budget32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,107,328 (-1,536) |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | storage | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | swap_existing_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | swap_new_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_entry_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_entry_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_hit_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_miss_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_extend_new32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | stable | 100,000 | try_fold_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_fold_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_next_key_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | upsert_existing_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | upsert_new_single | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_full | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_prefix32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_try_next_seek75_page32 | 18,415,616 → 18,415,616 (0) | 7,929,856 → 7,929,856 (0) | 7,108,864 → 7,108,864 (0) |
| node-store | retained | 100 | contains-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | contains-missing | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | contains-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-missing | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | get-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-try-next | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | insert-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 37,120 (3,072) |
| node-store | retained | 100 | insert-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-after-last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-ids-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next-id | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 20,224 → 34,048 (13,824) |
| node-store | retained | 100 | remove-batch | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 29,440 (-4,608) |
| node-store | retained | 100 | remove-missing | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | remove-single | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 32,512 (-1,536) |
| node-store | retained | 100 | scan-after-last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-after-removed | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | scan-middle | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-256 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-prefix | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 10,000 | contains-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | contains-missing | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | contains-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | edit-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | edit-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | get-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | get-missing | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | get-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | ids-full | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | ids-try-next | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | insert-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,023,232 (3,072) |
| node-store | retained | 10,000 | insert-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,021,696 (1,536) |
| node-store | retained | 10,000 | is-empty | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-from-after-last | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-from-middle | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-full | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-ids-full | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-try-next | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-try-next-id | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | len | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | populate | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 20,224 → 1,020,160 (999,936) |
| node-store | retained | 10,000 | remove-batch | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 960,256 (-59,904) |
| node-store | retained | 10,000 | remove-missing | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | remove-single | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,014,528 (-5,632) |
| node-store | retained | 10,000 | scan-after-last | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-after-removed | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | scan-middle | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-pages-256 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-pages-32 | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-prefix | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-zero | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 100,000 | contains-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | contains-missing | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | contains-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | edit-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | edit-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | get-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | get-missing | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | get-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | ids-full | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | ids-try-next | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | insert-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,019,584 (3,072) |
| node-store | retained | 100,000 | insert-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,018,048 (1,536) |
| node-store | retained | 100,000 | is-empty | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-from-after-last | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-from-middle | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-full | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-ids-full | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-try-next | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-try-next-id | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | len | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | populate | 18,415,616 → 27,852,800 (9,437,184) | 65,536 → 65,536 (0) | 20,224 → 10,016,512 (9,996,288) |
| node-store | retained | 100,000 | remove-batch | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 9,841,920 (-174,592) |
| node-store | retained | 100,000 | remove-missing | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | remove-single | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,010,880 (-5,632) |
| node-store | retained | 100,000 | scan-after-last | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-after-removed | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | scan-middle | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-pages-256 | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-pages-32 | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-prefix | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-zero | 27,852,800 → 27,852,800 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100 | contains-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | contains-missing | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | contains-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-missing | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | get-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-try-next | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | insert-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 37,120 (3,072) |
| node-store | stable | 100 | insert-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-after-last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-ids-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next-id | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 20,224 → 34,048 (13,824) |
| node-store | stable | 100 | remove-batch | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 29,440 (-4,608) |
| node-store | stable | 100 | remove-missing | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | remove-single | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 32,512 (-1,536) |
| node-store | stable | 100 | scan-after-last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-after-removed | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | scan-middle | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-256 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-prefix | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 10,000 | contains-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | contains-missing | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | contains-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | edit-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | edit-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | get-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | get-missing | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | get-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | ids-full | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | ids-try-next | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | insert-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,023,232 (3,072) |
| node-store | stable | 10,000 | insert-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,021,696 (1,536) |
| node-store | stable | 10,000 | is-empty | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-from-after-last | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-from-middle | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-full | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-ids-full | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-try-next | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-try-next-id | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 20,224 → 1,020,160 (999,936) |
| node-store | stable | 10,000 | remove-batch | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 960,256 (-59,904) |
| node-store | stable | 10,000 | remove-missing | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | remove-single | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,014,528 (-5,632) |
| node-store | stable | 10,000 | scan-after-last | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-after-removed | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | scan-middle | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-pages-256 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-pages-32 | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-prefix | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-zero | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 100,000 | contains-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | contains-missing | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | contains-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | edit-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | edit-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | get-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | get-missing | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | get-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | ids-full | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | ids-try-next | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | insert-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,019,584 (3,072) |
| node-store | stable | 100,000 | insert-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,018,048 (1,536) |
| node-store | stable | 100,000 | is-empty | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-from-after-last | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-from-middle | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-full | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-ids-full | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-try-next | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-try-next-id | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 11,075,584 (9,437,184) | 20,224 → 10,016,512 (9,996,288) |
| node-store | stable | 100,000 | remove-batch | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 9,841,920 (-174,592) |
| node-store | stable | 100,000 | remove-missing | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | remove-single | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,010,880 (-5,632) |
| node-store | stable | 100,000 | scan-after-last | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-after-removed | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | scan-middle | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-pages-256 | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-pages-32 | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-prefix | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-zero | 18,415,616 → 18,415,616 (0) | 11,075,584 → 11,075,584 (0) | 10,016,512 → 10,016,512 (0) |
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
| set | retained | 100 | all-false-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | all-true-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | any-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | any-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 20,480 (-9,216) |
| set | retained | 100 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | clear-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | copied-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 40,704 (11,008) |
| set | retained | 100 | copy-into-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 30,208 → 40,704 (10,496) |
| set | retained | 100 | difference-half-overlap | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 40,192 → 48,128 (7,936) |
| set | retained | 100 | difference-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 40,704 → 48,128 (7,424) |
| set | retained | 100 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | find-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | find-last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | find-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | fold-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | for-each-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | from-iter-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 40,704 (11,008) |
| set | retained | 100 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | insert-new-one | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | intersection-half-overlap | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 40,192 → 48,128 (7,936) |
| set | retained | 100 | intersection-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 40,704 → 48,128 (7,424) |
| set | retained | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | new-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 30,208 (512) |
| set | retained | 100 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 27,648 (-2,048) |
| set | retained | 100 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 20,224 → 29,696 (9,472) |
| set | retained | 100 | range-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | read-page-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 27,648 (-2,048) |
| set | retained | 100 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | take-present-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 28,672 (-1,024) |
| set | retained | 100 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 31,744 (2,048) |
| set | retained | 100 | try-fold-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 29,696 → 29,696 (0) |
| set | retained | 100 | union-half-overlap | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 40,192 → 54,272 (14,080) |
| set | retained | 100 | union-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 40,704 → 54,272 (13,568) |
| set | retained | 10,000 | all-false-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | all-true-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | any-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | any-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 20,480 (-471,040) |
| set | retained | 10,000 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | clear-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | copied-full | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 491,520 → 1,172,224 (680,704) |
| set | retained | 10,000 | copy-into-full-bounded | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 492,032 → 1,172,224 (680,192) |
| set | retained | 10,000 | difference-half-overlap | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | retained | 10,000 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | find-first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | find-last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | find-miss | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | first | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | fold-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | for-each-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | from-iter-full | 18,415,616 → 19,464,192 (1,048,576) | 65,536 → 65,536 (0) | 491,520 → 1,172,224 (680,704) |
| set | retained | 10,000 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | insert-new-one | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | intersection-half-overlap | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 19,464,192 → 19,464,192 (0) | 65,536 → 65,536 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | retained | 10,000 | is-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | last | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | len | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | new-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 492,032 (512) |
| set | retained | 10,000 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 490,496 (-1,024) |
| set | retained | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 20,224 → 491,520 (471,296) |
| set | retained | 10,000 | range-empty | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | read-page-zero | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 307,200 (-184,320) |
| set | retained | 10,000 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | take-present-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 489,472 (-2,048) |
| set | retained | 10,000 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 493,568 (2,048) |
| set | retained | 10,000 | try-fold-full | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 65,536 → 65,536 (0) | 491,520 → 491,520 (0) |
| set | retained | 10,000 | union-half-overlap | 19,464,192 → 20,512,768 (1,048,576) | 65,536 → 65,536 (0) | 1,171,712 → 2,193,408 (1,021,696) |
| set | retained | 10,000 | union-half-overlap-bounded | 19,464,192 → 20,512,768 (1,048,576) | 65,536 → 65,536 (0) | 1,172,224 → 2,193,408 (1,021,184) |
| set | retained | 100,000 | all-false-first | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | all-true-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | any-first | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | any-miss | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | clear-full-bounded | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 20,480 (-4,725,760) |
| set | retained | 100,000 | clear-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | clear-zero | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | contains-hit-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | contains-miss-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | copied-full | 22,609,920 → 29,949,952 (7,340,032) | 65,536 → 65,536 (0) | 4,746,240 → 11,543,296 (6,797,056) |
| set | retained | 100,000 | copy-into-full-bounded | 22,609,920 → 29,949,952 (7,340,032) | 65,536 → 65,536 (0) | 4,746,752 → 11,543,296 (6,796,544) |
| set | retained | 100,000 | difference-half-overlap | 29,949,952 → 33,095,680 (3,145,728) | 65,536 → 65,536 (0) | 11,542,784 → 14,943,232 (3,400,448) |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 29,949,952 → 33,095,680 (3,145,728) | 65,536 → 65,536 (0) | 11,543,296 → 14,943,232 (3,399,936) |
| set | retained | 100,000 | extend-existing-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | extend-new-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | retained | 100,000 | find-first | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | find-last | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | find-miss | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | first | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | fold-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | for-each-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | from-iter-full | 22,609,920 → 29,949,952 (7,340,032) | 65,536 → 65,536 (0) | 4,746,240 → 11,543,296 (6,797,056) |
| set | retained | 100,000 | get-hit-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | get-miss-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | insert-existing-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | insert-new-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | retained | 100,000 | insert-new-one | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | intersection-half-overlap | 29,949,952 → 33,095,680 (3,145,728) | 65,536 → 65,536 (0) | 11,542,784 → 14,943,232 (3,400,448) |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 29,949,952 → 33,095,680 (3,145,728) | 65,536 → 65,536 (0) | 11,543,296 → 14,943,232 (3,399,936) |
| set | retained | 100,000 | is-empty | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-from-75pct-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-reverse-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | iter-reverse-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | last | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | len | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | new-empty | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,752 (512) |
| set | retained | 100,000 | pop-first-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | pop-last-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | populate | 18,415,616 → 22,609,920 (4,194,304) | 65,536 → 65,536 (0) | 20,224 → 4,746,240 (4,726,016) |
| set | retained | 100,000 | range-empty | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | range-middle-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | range-reverse-middle-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | read-page-middle-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | read-page-reverse-middle-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | read-page-zero | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | remove-miss-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | remove-present-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | retain-even-full-bounded | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 2,919,424 (-1,826,816) |
| set | retained | 100,000 | take-miss-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | take-present-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | retained | 100,000 | try-extend-existing-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | try-extend-new-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | retained | 100,000 | try-fold-full | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | try-next-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 22,609,920 → 22,609,920 (0) | 65,536 → 65,536 (0) | 4,746,240 → 4,746,240 (0) |
| set | retained | 100,000 | union-half-overlap | 29,949,952 → 39,387,136 (9,437,184) | 65,536 → 65,536 (0) | 11,542,784 → 21,744,640 (10,201,856) |
| set | retained | 100,000 | union-half-overlap-bounded | 29,949,952 → 39,387,136 (9,437,184) | 65,536 → 65,536 (0) | 11,543,296 → 21,744,640 (10,201,344) |
| set | stable | 100 | all-false-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | all-true-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | any-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | any-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 20,480 (-9,216) |
| set | stable | 100 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | clear-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | copied-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 40,704 (11,008) |
| set | stable | 100 | copy-into-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 30,208 → 40,704 (10,496) |
| set | stable | 100 | difference-half-overlap | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 40,192 → 48,128 (7,936) |
| set | stable | 100 | difference-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 40,704 → 48,128 (7,424) |
| set | stable | 100 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | find-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | find-last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | find-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | fold-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | for-each-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | from-iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 40,704 (11,008) |
| set | stable | 100 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | insert-new-one | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | intersection-half-overlap | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 40,192 → 48,128 (7,936) |
| set | stable | 100 | intersection-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 40,704 → 48,128 (7,424) |
| set | stable | 100 | is-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | new-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 30,208 (512) |
| set | stable | 100 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 27,648 (-2,048) |
| set | stable | 100 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 20,224 → 29,696 (9,472) |
| set | stable | 100 | range-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | read-page-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 27,648 (-2,048) |
| set | stable | 100 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | take-present-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 28,672 (-1,024) |
| set | stable | 100 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 31,744 (2,048) |
| set | stable | 100 | try-fold-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 29,696 → 29,696 (0) |
| set | stable | 100 | union-half-overlap | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 40,192 → 54,272 (14,080) |
| set | stable | 100 | union-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 40,704 → 54,272 (13,568) |
| set | stable | 10,000 | all-false-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | all-true-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | any-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | any-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 20,480 (-471,040) |
| set | stable | 10,000 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | clear-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | copied-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 491,520 → 1,172,224 (680,704) |
| set | stable | 10,000 | copy-into-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 492,032 → 1,172,224 (680,192) |
| set | stable | 10,000 | difference-half-overlap | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | stable | 10,000 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | find-first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | find-last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | find-miss | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | first | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | fold-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | for-each-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | from-iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 2,686,976 (1,048,576) | 491,520 → 1,172,224 (680,704) |
| set | stable | 10,000 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | insert-new-one | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | intersection-half-overlap | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,171,712 → 1,512,448 (340,736) |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 2,686,976 → 2,686,976 (0) | 1,172,224 → 1,512,448 (340,224) |
| set | stable | 10,000 | is-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | last | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | len | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | new-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 492,032 (512) |
| set | stable | 10,000 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 490,496 (-1,024) |
| set | stable | 10,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 20,224 → 491,520 (471,296) |
| set | stable | 10,000 | range-empty | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | read-page-zero | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 307,200 (-184,320) |
| set | stable | 10,000 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | take-present-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 489,472 (-2,048) |
| set | stable | 10,000 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 493,568 (2,048) |
| set | stable | 10,000 | try-fold-full | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 1,638,400 → 1,638,400 (0) | 491,520 → 491,520 (0) |
| set | stable | 10,000 | union-half-overlap | 18,415,616 → 18,415,616 (0) | 2,686,976 → 3,735,552 (1,048,576) | 1,171,712 → 2,193,408 (1,021,696) |
| set | stable | 10,000 | union-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 2,686,976 → 3,735,552 (1,048,576) | 1,172,224 → 2,193,408 (1,021,184) |
| set | stable | 100,000 | all-false-first | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | all-true-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | any-first | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | any-miss | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | clear-full-bounded | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 20,480 (-4,725,760) |
| set | stable | 100,000 | clear-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | clear-zero | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | contains-hit-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | contains-miss-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | copied-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 13,172,736 (7,340,032) | 4,746,240 → 11,543,296 (6,797,056) |
| set | stable | 100,000 | copy-into-full-bounded | 18,415,616 → 18,415,616 (0) | 5,832,704 → 13,172,736 (7,340,032) | 4,746,752 → 11,543,296 (6,796,544) |
| set | stable | 100,000 | difference-half-overlap | 18,415,616 → 18,415,616 (0) | 13,172,736 → 16,318,464 (3,145,728) | 11,542,784 → 14,943,232 (3,400,448) |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 13,172,736 → 16,318,464 (3,145,728) | 11,543,296 → 14,943,232 (3,399,936) |
| set | stable | 100,000 | extend-existing-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | extend-new-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | stable | 100,000 | find-first | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | find-last | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | find-miss | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | first | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | fold-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | for-each-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | from-iter-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 13,172,736 (7,340,032) | 4,746,240 → 11,543,296 (6,797,056) |
| set | stable | 100,000 | get-hit-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | get-miss-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | insert-existing-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | insert-new-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | stable | 100,000 | insert-new-one | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | intersection-half-overlap | 18,415,616 → 18,415,616 (0) | 13,172,736 → 16,318,464 (3,145,728) | 11,542,784 → 14,943,232 (3,400,448) |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 13,172,736 → 16,318,464 (3,145,728) | 11,543,296 → 14,943,232 (3,399,936) |
| set | stable | 100,000 | is-empty | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-reverse-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | iter-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | last | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | len | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | new-empty | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,752 (512) |
| set | stable | 100,000 | pop-first-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | pop-last-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | populate | 18,415,616 → 18,415,616 (0) | 1,638,400 → 5,832,704 (4,194,304) | 20,224 → 4,746,240 (4,726,016) |
| set | stable | 100,000 | range-empty | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | range-middle-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | range-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | read-page-middle-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | read-page-reverse-middle-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | read-page-zero | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | remove-miss-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | remove-present-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | retain-even-full-bounded | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 2,919,424 (-1,826,816) |
| set | stable | 100,000 | take-miss-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | take-present-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,745,216 (-1,024) |
| set | stable | 100,000 | try-extend-existing-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | try-extend-new-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,748,288 (2,048) |
| set | stable | 100,000 | try-fold-full | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | try-next-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 18,415,616 → 18,415,616 (0) | 5,832,704 → 5,832,704 (0) | 4,746,240 → 4,746,240 (0) |
| set | stable | 100,000 | union-half-overlap | 18,415,616 → 18,415,616 (0) | 13,172,736 → 22,609,920 (9,437,184) | 11,542,784 → 21,744,640 (10,201,856) |
| set | stable | 100,000 | union-half-overlap-bounded | 18,415,616 → 18,415,616 (0) | 13,172,736 → 22,609,920 (9,437,184) | 11,543,296 → 21,744,640 (10,201,344) |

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
- Input JSON SHA-256: `f02c5b526494ade522a114c604f1dc404d8d5191e3aec44cd0b29c6f00f92a37`; generator SHA-256: `a8358ec442cc0afec0ef60f6ded430483898620cda3d202ea96ea9000401b0f4`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,033,735 | `fed9953c8658a3fc517448f95d2508c1914355c537289dc46108a3f4584d3052` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,033,780 | `c6303bf8d918ad0aeebd18e3522550d640e8cc9693d84d8a0b361d67d9924bd8` |
| [blob-retained](artifacts/blob-retained.wasm) | 985,612 | `0ad84cf0cf3f73eb083d53d885c2e970c004854723e767cd2671068ba1ad3547` |
| [blob-stable](artifacts/blob-stable.wasm) | 985,636 | `9aae69f23f9f394a43507c615aacc8ab517b9ecd71efdbe8973d3214286ad65a` |
| [cell-retained](artifacts/cell-retained.wasm) | 985,094 | `0f3dc9f3e11ed0feaf0b40e7cd406d306b7a30f3ed59ebeafeb06eea9ad36fb0` |
| [cell-stable](artifacts/cell-stable.wasm) | 985,139 | `ed211e8bb979e839d6f7f80bc802bf44faeca423e03f9a45b7552e3e80d8fb58` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,033,559 | `4dbef991122ea0920b7bc443c26227f5656f9bfc2e6c3ac5f49a84bca34837ac` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,033,604 | `2560ba71ee81685fda2f49fc0ca728fbbbe0b07e67893c8eb9f8f410cdc8eadf` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,030,164 | `a0ecbd14bb2e6ec86587ea16a053cc927facc79cc845c8cf4673c2dea285b5d3` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,030,209 | `5878defdb1618da16ad07a46808ffcfe21fc0bfa55d750fdeee53f3c6e6fa50c` |
| [map-retained](artifacts/map-retained.wasm) | 1,212,323 | `1f3d0f3bcc72b122460360e751eb6f447021cf300687febd9c8a0b7272c9268f` |
| [map-stable](artifacts/map-stable.wasm) | 1,211,263 | `f8ece085e764051983545c28f6674091fd7b3633ed7f0bd3da5da39b2f91e76c` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,063,731 | `26611189177196fb42b7ec9101cebb39891c885669899f04f55b663343334d7c` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,063,786 | `d9d98c2ad57fbdbc1f324fa4f0140973ac2e3f980eee83e108c20031c5282015` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,002,741 | `264e53030393df9bc63523897c1a777d9cdeb12869e9e97e86a4f40da7d4e3d7` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,002,765 | `af9687ed76be9cf732d91ed71be694fa0632d434a7b2d71e1301d5bf9741bccb` |
| [set-retained](artifacts/set-retained.wasm) | 1,136,942 | `3ed25142a168eb14b2f1c0f3911fb899379405ef48d5e2cff44c55f3dabf863f` |
| [set-stable](artifacts/set-stable.wasm) | 1,137,014 | `0beff9d5739aa3cea7b6866480624f5ed4ae4560e1334e2ecf82a6aee641c236` |
