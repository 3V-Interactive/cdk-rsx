# cdk-rsx collection API benchmark — 2026-10-16 23:43:55 UTC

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
| append-log | retained | 100 | populate | 100 / entry | 1 | 724,000 | 628,527 | 7,240 | 6,285.27 |
| append-log | retained | 100 | prune_before_budget256 | 100 / entry | 1 | 233,095 | 137,481 | 2,330.95 | 1,374.81 |
| append-log | retained | 100 | prune_before_budget32 | 32 / entry | 1 | 199,964 | 104,350 | 6,248.88 | 3,260.94 |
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
| append-log | retained | 10,000 | populate | 10,000 / entry | 20 | 58,030,860 | 56,121,334 | 5,803.09 | 5,612.13 |
| append-log | retained | 10,000 | prune_before_budget256 | 256 / entry | 1 | 291,390 | 195,776 | 1,138.24 | 764.75 |
| append-log | retained | 10,000 | prune_before_budget32 | 32 / entry | 1 | 202,945 | 107,331 | 6,342.03 | 3,354.09 |
| append-log | retained | 10,000 | prune_before_noop | 1 / call | 1 | 106,401 | 10,787 | 106,401 | 10,787 |
| append-log | retained | 10,000 | prune_before_single | 1 / entry | 1 | 189,740 | 94,126 | 189,740 | 94,126 |
| append-log | retained | 10,000 | read_page_end | 1 / call | 1 | 104,075 | 11,756 | 104,075 | 11,756 |
| append-log | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 191,344 | 99,025 | 5,979.50 | 3,094.53 |
| append-log | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 187,632 | 95,313 | 23,454 | 11,914.12 |
| append-log | retained | 100,000 | append_batch32 | 32 / entry | 1 | 673,204 | 577,735 | 21,037.62 | 18,054.22 |
| append-log | retained | 100,000 | append_single | 1 / entry | 1 | 350,565 | 254,951 | 350,565 | 254,951 |
| append-log | retained | 100,000 | first_position | 1 / call | 1 | 104,474 | 12,155 | 104,474 | 12,155 |
| append-log | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,409,397 | 1,317,196 | 44,043.66 | 41,162.38 |
| append-log | retained | 100,000 | get_hit_single | 1 / entry | 1 | 267,166 | 174,847 | 267,166 | 174,847 |
| append-log | retained | 100,000 | get_miss_single | 1 / entry | 1 | 104,702 | 12,383 | 104,702 | 12,383 |
| append-log | retained | 100,000 | is_empty | 1 / call | 1 | 104,476 | 12,157 | 104,476 | 12,157 |
| append-log | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,269,847 | 26,177,528 | 525.39 | 523.54 |
| append-log | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,512,275 | 52,419,956 | 525.12 | 524.20 |
| append-log | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,269,840 | 26,177,521 | 525.39 | 523.54 |
| append-log | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,512,268 | 52,419,949 | 525.12 | 524.20 |
| append-log | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,270,104 | 26,177,802 | 525.39 | 523.55 |
| append-log | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,512,532 | 52,420,230 | 525.13 | 524.20 |
| append-log | retained | 100,000 | iter_from_end | 1 / call | 1 | 105,266 | 12,947 | 105,266 | 12,947 |
| append-log | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 282,618 | 190,299 | 8,831.81 | 5,946.84 |
| append-log | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,611,508 | 51,519,189 | 516.12 | 515.19 |
| append-log | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 121,357 | 29,038 | 3,792.41 | 907.44 |
| append-log | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 271,612 | 179,293 | 8,487.88 | 5,602.91 |
| append-log | retained | 100,000 | iter_remaining | 1 / call | 1 | 266,906 | 174,587 | 266,906 | 174,587 |
| append-log | retained | 100,000 | iter_size_hint | 1 / call | 1 | 266,621 | 174,302 | 266,621 | 174,302 |
| append-log | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,512,262 | 50,419,943 | 505.12 | 504.20 |
| append-log | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 282,037 | 189,718 | 8,813.66 | 5,928.69 |
| append-log | retained | 100,000 | len | 1 / call | 1 | 104,485 | 12,166 | 104,485 | 12,166 |
| append-log | retained | 100,000 | next_position | 1 / call | 1 | 104,474 | 12,155 | 104,474 | 12,155 |
| append-log | retained | 100,000 | populate | 100,000 / entry | 196 | 610,370,525 | 591,657,233 | 6,103.71 | 5,916.57 |
| append-log | retained | 100,000 | prune_before_budget256 | 256 / entry | 1 | 374,766 | 279,152 | 1,463.93 | 1,090.44 |
| append-log | retained | 100,000 | prune_before_budget32 | 32 / entry | 1 | 283,367 | 187,753 | 8,855.22 | 5,867.28 |
| append-log | retained | 100,000 | prune_before_noop | 1 / call | 1 | 106,401 | 10,787 | 106,401 | 10,787 |
| append-log | retained | 100,000 | prune_before_single | 1 / entry | 1 | 189,740 | 94,126 | 189,740 | 94,126 |
| append-log | retained | 100,000 | read_page_end | 1 / call | 1 | 104,075 | 11,756 | 104,075 | 11,756 |
| append-log | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 271,265 | 178,946 | 8,477.03 | 5,592.06 |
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
| append-log | stable | 100 | populate | 100 / entry | 1 | 850,249 | 754,446 | 8,502.49 | 7,544.46 |
| append-log | stable | 100 | prune_before_budget256 | 100 / entry | 1 | 389,890 | 293,946 | 3,898.90 | 2,939.46 |
| append-log | stable | 100 | prune_before_budget32 | 32 / entry | 1 | 359,910 | 263,966 | 11,247.19 | 8,248.94 |
| append-log | stable | 100 | prune_before_noop | 1 / call | 1 | 187,456 | 91,512 | 187,456 | 91,512 |
| append-log | stable | 100 | prune_before_single | 1 / entry | 1 | 350,614 | 254,670 | 350,614 | 254,670 |
| append-log | stable | 100 | read_page_end | 1 / call | 1 | 185,130 | 92,481 | 185,130 | 92,481 |
| append-log | stable | 100 | read_page_middle32 | 32 / entry | 1 | 193,683 | 100,926 | 6,052.59 | 3,153.94 |
| append-log | stable | 100 | read_page_tail32 | 8 / entry | 1 | 190,189 | 97,426 | 23,773.62 | 12,178.25 |
| append-log | stable | 10,000 | append_batch32 | 32 / entry | 1 | 663,990 | 568,191 | 20,749.69 | 17,755.97 |
| append-log | stable | 10,000 | append_single | 1 / entry | 1 | 520,269 | 424,325 | 520,269 | 424,325 |
| append-log | stable | 10,000 | first_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 354,824 | 262,293 | 11,088.25 | 8,196.66 |
| append-log | stable | 10,000 | get_hit_single | 1 / entry | 1 | 187,699 | 95,050 | 187,699 | 95,050 |
| append-log | stable | 10,000 | get_miss_single | 1 / entry | 1 | 185,757 | 93,108 | 185,757 | 93,108 |
| append-log | stable | 10,000 | is_empty | 1 / call | 1 | 185,531 | 92,882 | 185,531 | 92,882 |
| append-log | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,334,064 | 3,241,415 | 666.68 | 648.15 |
| append-log | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,399,952 | 6,307,303 | 640.00 | 630.73 |
| append-log | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,334,057 | 3,241,408 | 666.68 | 648.15 |
| append-log | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,399,945 | 6,307,296 | 639.99 | 630.73 |
| append-log | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,334,321 | 3,241,689 | 666.73 | 648.21 |
| append-log | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,400,209 | 6,307,577 | 640.02 | 630.76 |
| append-log | stable | 10,000 | iter_from_end | 1 / call | 1 | 186,233 | 93,584 | 186,233 | 93,584 |
| append-log | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 286,287 | 193,638 | 8,946.47 | 6,051.19 |
| append-log | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,309,185 | 6,216,536 | 630.92 | 621.65 |
| append-log | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 205,564 | 112,915 | 6,423.88 | 3,528.59 |
| append-log | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 275,835 | 183,072 | 8,619.84 | 5,721 |
| append-log | stable | 10,000 | iter_remaining | 1 / call | 1 | 187,335 | 94,686 | 187,335 | 94,686 |
| append-log | stable | 10,000 | iter_size_hint | 1 / call | 1 | 187,170 | 94,512 | 187,170 | 94,512 |
| append-log | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,199,939 | 6,107,290 | 619.99 | 610.73 |
| append-log | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 285,706 | 193,057 | 8,928.31 | 6,033.03 |
| append-log | stable | 10,000 | len | 1 / call | 1 | 185,540 | 92,891 | 185,540 | 92,891 |
| append-log | stable | 10,000 | next_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 10,000 | populate | 10,000 / entry | 20 | 57,234,249 | 55,318,123 | 5,723.42 | 5,531.81 |
| append-log | stable | 10,000 | prune_before_budget256 | 256 / entry | 1 | 443,108 | 347,164 | 1,730.89 | 1,356.11 |
| append-log | stable | 10,000 | prune_before_budget32 | 32 / entry | 1 | 362,391 | 266,447 | 11,324.72 | 8,326.47 |
| append-log | stable | 10,000 | prune_before_noop | 1 / call | 1 | 187,456 | 91,512 | 187,456 | 91,512 |
| append-log | stable | 10,000 | prune_before_single | 1 / entry | 1 | 350,614 | 254,670 | 350,614 | 254,670 |
| append-log | stable | 10,000 | read_page_end | 1 / call | 1 | 185,130 | 92,481 | 185,130 | 92,481 |
| append-log | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 275,488 | 182,725 | 8,609 | 5,710.16 |
| append-log | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 190,075 | 97,426 | 23,759.38 | 12,178.25 |
| append-log | stable | 100,000 | append_batch32 | 32 / entry | 1 | 664,302 | 568,503 | 20,759.44 | 17,765.72 |
| append-log | stable | 100,000 | append_single | 1 / entry | 1 | 511,346 | 415,402 | 511,346 | 415,402 |
| append-log | stable | 100,000 | first_position | 1 / call | 1 | 185,529 | 92,880 | 185,529 | 92,880 |
| append-log | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 923,044 | 830,513 | 28,845.12 | 25,953.53 |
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
| append-log | stable | 100,000 | populate | 100,000 / entry | 196 | 610,439,960 | 591,661,988 | 6,104.40 | 5,916.62 |
| append-log | stable | 100,000 | prune_before_budget256 | 256 / entry | 1 | 525,780 | 429,836 | 2,053.83 | 1,679.05 |
| append-log | stable | 100,000 | prune_before_budget32 | 32 / entry | 1 | 442,725 | 346,781 | 13,835.16 | 10,836.91 |
| append-log | stable | 100,000 | prune_before_noop | 1 / call | 1 | 187,456 | 91,512 | 187,456 | 91,512 |
| append-log | stable | 100,000 | prune_before_single | 1 / entry | 1 | 350,614 | 254,670 | 350,614 | 254,670 |
| append-log | stable | 100,000 | read_page_end | 1 / call | 1 | 185,130 | 92,481 | 185,130 | 92,481 |
| append-log | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 273,854 | 181,091 | 8,557.94 | 5,659.09 |
| append-log | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 190,075 | 97,426 | 23,759.38 | 12,178.25 |
| blob | retained | 100 | append_byte | 1 / byte | 1 | 194,660 | 99,543 | 194,660 | 99,543 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 404,823 | 309,441 | 25.30 | 19.34 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 104,683 | 9,566 | 104,683 | 9,566 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 104,160 | 11,916 | 104,160 | 11,916 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 130,799 | 38,555 | 1,307.99 | 385.55 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 118,895 | 26,651 | 1,188.95 | 266.51 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 114,891 | 22,647 | 1,795.17 | 353.86 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 105,713 | 13,469 | 105,713 | 13,469 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 115,619 | 23,375 | 2,312.38 | 467.50 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 104,531 | 12,287 | 104,531 | 12,287 |
| blob | retained | 100 | finish | 1 / call | 1 | 186,107 | 90,990 | 186,107 | 90,990 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 104,667 | 9,540 | 104,667 | 9,540 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 104,435 | 12,191 | 104,435 | 12,191 |
| blob | retained | 100 | len | 1 / call | 1 | 104,443 | 12,199 | 104,443 | 12,199 |
| blob | retained | 100 | populate | 100 / byte | 1 | 393,901 | 298,674 | 3,939.01 | 2,986.74 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 114,402 | 22,158 | 7,150.12 | 1,384.88 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 104,842 | 12,598 | 104,842 | 12,598 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 114,842 | 22,598 | 1,794.41 | 353.09 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 115,298 | 23,054 | 1,152.98 | 230.54 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 114,780 | 22,536 | 2,295.60 | 450.72 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 105,511 | 13,267 | 105,511 | 13,267 |
| blob | retained | 100 | stats | 1 / call | 1 | 104,368 | 12,124 | 104,368 | 12,124 |
| blob | retained | 10,000 | append_byte | 1 / byte | 1 | 355,139 | 259,774 | 355,139 | 259,774 |
| blob | retained | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 404,806 | 309,441 | 25.30 | 19.34 |
| blob | retained | 10,000 | append_empty | 1 / call | 1 | 105,162 | 9,797 | 105,162 | 9,797 |
| blob | retained | 10,000 | builder_stats | 1 / call | 1 | 104,408 | 12,158 | 104,408 | 12,158 |
| blob | retained | 10,000 | cursor_full_chunk16000 | 10,000 / byte | 1 | 309,753 | 217,509 | 30.98 | 21.75 |
| blob | retained | 10,000 | cursor_full_chunk4096 | 10,000 / byte | 1 | 309,155 | 216,911 | 30.92 | 21.69 |
| blob | retained | 10,000 | cursor_prefix64 | 64 / byte | 1 | 114,891 | 22,647 | 1,795.17 | 353.86 |
| blob | retained | 10,000 | cursor_seek_eof | 1 / call | 1 | 105,713 | 13,469 | 105,713 | 13,469 |
| blob | retained | 10,000 | cursor_seek_middle128 | 128 / byte | 1 | 116,380 | 24,136 | 909.22 | 188.56 |
| blob | retained | 10,000 | cursor_seek_past_eof | 1 / call | 1 | 104,531 | 12,287 | 104,531 | 12,287 |
| blob | retained | 10,000 | finish | 1 / call | 1 | 186,586 | 91,221 | 186,586 | 91,221 |
| blob | retained | 10,000 | finish_idempotent | 1 / call | 1 | 104,656 | 9,529 | 104,656 | 9,529 |
| blob | retained | 10,000 | is_empty | 1 / call | 1 | 104,435 | 12,191 | 104,435 | 12,191 |
| blob | retained | 10,000 | len | 1 / call | 1 | 104,443 | 12,199 | 104,443 | 12,199 |
| blob | retained | 10,000 | populate | 10,000 / byte | 1 | 403,935 | 308,443 | 40.39 | 30.84 |
| blob | retained | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 194,402 | 102,158 | 12,150.12 | 6,384.88 |
| blob | retained | 10,000 | read_range_eof | 1 / call | 1 | 104,842 | 12,598 | 104,842 | 12,598 |
| blob | retained | 10,000 | read_range_first64 | 64 / byte | 1 | 114,842 | 22,598 | 1,794.41 | 353.09 |
| blob | retained | 10,000 | read_range_full | 10,000 / byte | 1 | 308,920 | 216,558 | 30.89 | 21.66 |
| blob | retained | 10,000 | read_range_middle128 | 128 / byte | 1 | 115,578 | 23,334 | 902.95 | 182.30 |
| blob | retained | 10,000 | read_range_past_eof | 1 / call | 1 | 105,502 | 13,258 | 105,502 | 13,258 |
| blob | retained | 10,000 | stats | 1 / call | 1 | 104,368 | 12,124 | 104,368 | 12,124 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 355,175 | 259,794 | 355,175 | 259,794 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 404,842 | 309,461 | 25.30 | 19.34 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 105,188 | 9,807 | 105,188 | 9,807 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 104,879 | 12,400 | 104,879 | 12,400 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,357,568 | 1,265,070 | 13.58 | 12.65 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,514,336 | 1,421,838 | 15.14 | 14.22 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 115,631 | 23,133 | 1,806.73 | 361.45 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 106,447 | 13,949 | 106,447 | 13,949 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 196,909 | 104,411 | 1,538.35 | 815.71 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 105,260 | 12,762 | 105,260 | 12,762 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 186,612 | 91,231 | 186,612 | 91,231 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 105,143 | 9,761 | 105,143 | 9,761 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 105,151 | 12,653 | 105,151 | 12,653 |
| blob | retained | 100,000 | len | 1 / call | 1 | 105,159 | 12,661 | 105,159 | 12,661 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,278,178 | 2,609,772 | 32.78 | 26.10 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 204,331 | 111,833 | 1,596.34 | 873.70 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 105,572 | 13,074 | 105,572 | 13,074 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 115,582 | 23,084 | 1,805.97 | 360.69 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,805,679 | 1,713,181 | 18.06 | 17.13 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 196,332 | 103,834 | 1,533.84 | 811.20 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 106,253 | 13,755 | 106,253 | 13,755 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 105,084 | 12,586 | 105,084 | 12,586 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 355,367 | 259,806 | 355,367 | 259,806 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 564,231 | 468,519 | 35.26 | 29.28 |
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
| blob | stable | 100 | populate | 100 / byte | 1 | 387,759 | 291,960 | 3,877.59 | 2,919.60 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 194,898 | 102,324 | 12,181.12 | 6,395.25 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 185,897 | 93,323 | 185,897 | 93,323 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 195,338 | 102,764 | 3,052.16 | 1,605.69 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 195,794 | 103,220 | 1,957.94 | 1,032.20 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 195,276 | 102,702 | 3,905.52 | 2,054.04 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 186,566 | 93,992 | 186,566 | 93,992 |
| blob | stable | 100 | stats | 1 / call | 1 | 185,423 | 92,849 | 185,423 | 92,849 |
| blob | stable | 10,000 | append_byte | 1 / byte | 1 | 355,621 | 259,926 | 355,621 | 259,926 |
| blob | stable | 10,000 | append_chunk16000 | 16,000 / byte | 1 | 564,214 | 468,519 | 35.26 | 29.28 |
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
| blob | stable | 10,000 | populate | 10,000 / byte | 1 | 397,779 | 301,843 | 39.78 | 30.18 |
| blob | stable | 10,000 | read_range_chunk_boundary128 | 16 / byte | 1 | 194,898 | 102,324 | 12,181.12 | 6,395.25 |
| blob | stable | 10,000 | read_range_eof | 1 / call | 1 | 185,897 | 93,323 | 185,897 | 93,323 |
| blob | stable | 10,000 | read_range_first64 | 64 / byte | 1 | 195,338 | 102,764 | 3,052.16 | 1,605.69 |
| blob | stable | 10,000 | read_range_full | 10,000 / byte | 1 | 309,416 | 216,724 | 30.94 | 21.67 |
| blob | stable | 10,000 | read_range_middle128 | 128 / byte | 1 | 196,074 | 103,500 | 1,531.83 | 808.59 |
| blob | stable | 10,000 | read_range_past_eof | 1 / call | 1 | 186,557 | 93,983 | 186,557 | 93,983 |
| blob | stable | 10,000 | stats | 1 / call | 1 | 185,423 | 92,849 | 185,423 | 92,849 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 435,657 | 339,946 | 435,657 | 339,946 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 727,402 | 631,691 | 45.46 | 39.48 |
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
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 4,056,808 | 3,385,745 | 40.57 | 33.86 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 204,426 | 111,598 | 1,597.08 | 871.86 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 186,627 | 93,799 | 186,627 | 93,799 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 196,078 | 103,250 | 3,063.72 | 1,613.28 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,883,769 | 1,790,941 | 18.84 | 17.91 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 276,828 | 184,000 | 2,162.72 | 1,437.50 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 187,304 | 94,467 | 187,304 | 94,467 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 186,135 | 93,298 | 186,135 | 93,298 |
| cell | retained | 100 | edit_each_byte | 100 / byte | 1 | 195,543 | 100,018 | 1,955.43 | 1,000.18 |
| cell | retained | 100 | get | 100 / byte | 1 | 109,475 | 17,149 | 1,094.75 | 171.49 |
| cell | retained | 100 | populate | 1 / set | 1 | 197,800 | 102,575 | 197,800 | 102,575 |
| cell | retained | 100 | replace_grow | 1 / call | 1 | 215,636 | 120,121 | 215,636 | 120,121 |
| cell | retained | 100 | replace_same_size | 1 / call | 1 | 195,870 | 100,355 | 195,870 | 100,355 |
| cell | retained | 100 | set_empty | 1 / call | 1 | 194,651 | 99,126 | 194,651 | 99,126 |
| cell | retained | 100 | set_grow | 1 / call | 1 | 211,975 | 116,460 | 211,975 | 116,460 |
| cell | retained | 100 | set_same_size | 1 / call | 1 | 192,084 | 96,582 | 192,084 | 96,582 |
| cell | retained | 100 | set_shrink | 1 / call | 1 | 192,714 | 97,189 | 192,714 | 97,189 |
| cell | retained | 10,000 | edit_each_byte | 10,000 / byte | 1 | 485,855 | 390,330 | 48.59 | 39.03 |
| cell | retained | 10,000 | get | 10,000 / byte | 1 | 288,109 | 195,783 | 28.81 | 19.58 |
| cell | retained | 10,000 | populate | 1 / set | 1 | 384,846 | 289,621 | 384,846 | 289,621 |
| cell | retained | 10,000 | replace_grow | 1 / call | 1 | 485,053 | 389,263 | 485,053 | 389,263 |
| cell | retained | 10,000 | replace_same_size | 1 / call | 1 | 484,129 | 388,339 | 484,129 | 388,339 |
| cell | retained | 10,000 | set_empty | 1 / call | 1 | 194,651 | 99,126 | 194,651 | 99,126 |
| cell | retained | 10,000 | set_grow | 1 / call | 1 | 382,399 | 286,609 | 382,399 | 286,609 |
| cell | retained | 10,000 | set_same_size | 1 / call | 1 | 381,475 | 285,685 | 381,475 | 285,685 |
| cell | retained | 10,000 | set_shrink | 1 / call | 1 | 207,207 | 111,417 | 207,207 | 111,417 |
| cell | retained | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,318,355 | 2,222,830 | 23.18 | 22.23 |
| cell | retained | 100,000 | get | 100,000 / byte | 1 | 1,428,109 | 1,335,783 | 14.28 | 13.36 |
| cell | retained | 100,000 | populate | 1 / set | 1 | 1,234,076 | 1,138,851 | 1,234,076 | 1,138,851 |
| cell | retained | 100,000 | replace_grow | 1 / call | 1 | 2,615,053 | 2,519,263 | 2,615,053 | 2,519,263 |
| cell | retained | 100,000 | replace_same_size | 1 / call | 1 | 2,614,129 | 2,518,339 | 2,614,129 | 2,518,339 |
| cell | retained | 100,000 | set_empty | 1 / call | 1 | 354,651 | 259,126 | 354,651 | 259,126 |
| cell | retained | 100,000 | set_grow | 1 / call | 1 | 1,292,399 | 1,196,609 | 1,292,399 | 1,196,609 |
| cell | retained | 100,000 | set_same_size | 1 / call | 1 | 1,291,475 | 1,195,685 | 1,291,475 | 1,195,685 |
| cell | retained | 100,000 | set_shrink | 1 / call | 1 | 982,207 | 886,417 | 982,207 | 886,417 |
| cell | stable | 100 | edit_each_byte | 100 / byte | 1 | 357,787 | 261,831 | 3,577.87 | 2,618.31 |
| cell | stable | 100 | get | 100 / byte | 1 | 192,037 | 99,280 | 1,920.37 | 992.80 |
| cell | stable | 100 | populate | 1 / set | 1 | 359,682 | 264,013 | 359,682 | 264,013 |
| cell | stable | 100 | replace_grow | 1 / call | 1 | 378,487 | 282,648 | 378,487 | 282,648 |
| cell | stable | 100 | replace_same_size | 1 / call | 1 | 358,343 | 262,384 | 358,343 | 262,384 |
| cell | stable | 100 | set_empty | 1 / call | 1 | 357,439 | 261,584 | 357,439 | 261,584 |
| cell | stable | 100 | set_grow | 1 / call | 1 | 373,169 | 277,324 | 373,169 | 277,324 |
| cell | stable | 100 | set_same_size | 1 / call | 1 | 352,888 | 257,056 | 352,888 | 257,056 |
| cell | stable | 100 | set_shrink | 1 / call | 1 | 353,518 | 257,663 | 353,518 | 257,663 |
| cell | stable | 10,000 | edit_each_byte | 10,000 / byte | 1 | 667,953 | 571,970 | 66.80 | 57.20 |
| cell | stable | 10,000 | get | 10,000 / byte | 1 | 390,300 | 297,516 | 39.03 | 29.75 |
| cell | stable | 10,000 | populate | 1 / set | 1 | 544,654 | 448,985 | 544,654 | 448,985 |
| cell | stable | 10,000 | replace_grow | 1 / call | 1 | 827,107 | 731,019 | 827,107 | 731,019 |
| cell | stable | 10,000 | replace_same_size | 1 / call | 1 | 826,183 | 730,095 | 826,183 | 730,095 |
| cell | stable | 10,000 | set_empty | 1 / call | 1 | 355,141 | 259,286 | 355,141 | 259,286 |
| cell | stable | 10,000 | set_grow | 1 / call | 1 | 543,428 | 447,194 | 543,428 | 447,194 |
| cell | stable | 10,000 | set_same_size | 1 / call | 1 | 542,504 | 446,270 | 542,504 | 446,270 |
| cell | stable | 10,000 | set_shrink | 1 / call | 1 | 368,236 | 272,002 | 368,236 | 272,002 |
| cell | stable | 100,000 | edit_each_byte | 100,000 / byte | 1 | 2,920,453 | 2,824,470 | 29.20 | 28.24 |
| cell | stable | 100,000 | get | 100,000 / byte | 1 | 2,030,300 | 1,937,516 | 20.30 | 19.38 |
| cell | stable | 100,000 | populate | 1 / set | 1 | 1,391,892 | 1,296,223 | 1,391,892 | 1,296,223 |
| cell | stable | 100,000 | replace_grow | 1 / call | 1 | 3,057,107 | 2,961,019 | 3,057,107 | 2,961,019 |
| cell | stable | 100,000 | replace_same_size | 1 / call | 1 | 3,056,183 | 2,960,095 | 3,056,183 | 2,960,095 |
| cell | stable | 100,000 | set_empty | 1 / call | 1 | 515,141 | 419,286 | 515,141 | 419,286 |
| cell | stable | 100,000 | set_grow | 1 / call | 1 | 1,373,428 | 1,277,194 | 1,373,428 | 1,277,194 |
| cell | stable | 100,000 | set_same_size | 1 / call | 1 | 1,372,504 | 1,276,270 | 1,372,504 | 1,276,270 |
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
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 336,262 | 240,695 | 10,508.19 | 7,521.72 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 189,860 | 94,293 | 189,860 | 94,293 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 336,946 | 241,379 | 10,529.56 | 7,543.09 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 190,010 | 94,443 | 190,010 | 94,443 |
| deque | retained | 100 | populate | 100 / entry | 1 | 703,423 | 608,130 | 7,034.23 | 6,081.30 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 344,980 | 249,444 | 10,780.62 | 7,795.12 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 189,721 | 94,154 | 189,721 | 94,154 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 345,376 | 249,840 | 10,793 | 7,807.50 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 189,731 | 94,164 | 189,731 | 94,164 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 105,715 | 13,396 | 105,715 | 13,396 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 111,660 | 19,341 | 3,489.38 | 604.41 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 108,224 | 15,905 | 13,528 | 1,988.12 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 233,282 | 137,715 | 2,332.82 | 1,377.15 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 199,921 | 104,354 | 6,247.53 | 3,261.06 |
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
| deque | retained | 10,000 | pop_back_batch32 | 32 / entry | 1 | 498,105 | 402,538 | 15,565.78 | 12,579.31 |
| deque | retained | 10,000 | pop_back_single | 1 / entry | 1 | 269,980 | 174,413 | 269,980 | 174,413 |
| deque | retained | 10,000 | pop_front_batch32 | 32 / entry | 1 | 340,138 | 244,571 | 10,629.31 | 7,642.84 |
| deque | retained | 10,000 | pop_front_single | 1 / entry | 1 | 190,010 | 94,443 | 190,010 | 94,443 |
| deque | retained | 10,000 | populate | 10,000 / entry | 20 | 56,547,449 | 54,639,071 | 5,654.74 | 5,463.91 |
| deque | retained | 10,000 | push_back_batch32 | 32 / entry | 1 | 505,476 | 409,909 | 15,796.12 | 12,809.66 |
| deque | retained | 10,000 | push_back_single | 1 / entry | 1 | 359,745 | 264,178 | 359,745 | 264,178 |
| deque | retained | 10,000 | push_front_batch32 | 32 / entry | 1 | 505,872 | 410,305 | 15,808.50 | 12,822.03 |
| deque | retained | 10,000 | push_front_single | 1 / entry | 1 | 189,731 | 94,164 | 189,731 | 94,164 |
| deque | retained | 10,000 | read_page_end | 1 / call | 1 | 105,715 | 13,396 | 105,715 | 13,396 |
| deque | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 191,935 | 99,616 | 5,997.97 | 3,113 |
| deque | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 188,224 | 95,905 | 23,528 | 11,988.12 |
| deque | retained | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 292,257 | 196,690 | 1,141.63 | 768.32 |
| deque | retained | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 202,902 | 107,335 | 6,340.69 | 3,354.22 |
| deque | retained | 10,000 | truncate_front_single | 1 / entry | 1 | 189,567 | 94,000 | 189,567 | 94,000 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 185,922 | 93,603 | 185,922 | 93,603 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 105,896 | 13,577 | 105,896 | 13,577 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,408,447 | 1,316,246 | 44,013.97 | 41,132.69 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 267,146 | 174,827 | 267,146 | 174,827 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 104,665 | 12,346 | 104,665 | 12,346 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 104,451 | 12,132 | 104,451 | 12,132 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,319,915 | 26,227,596 | 526.39 | 524.54 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,612,342 | 52,520,023 | 526.12 | 525.20 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,319,908 | 26,227,589 | 526.39 | 524.54 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,612,335 | 52,520,016 | 526.12 | 525.20 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,320,172 | 26,227,870 | 526.39 | 524.55 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,612,599 | 52,520,297 | 526.13 | 525.20 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 105,335 | 13,016 | 105,335 | 13,016 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 282,719 | 190,400 | 8,834.97 | 5,950 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,711,607 | 51,619,288 | 517.12 | 516.19 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 121,488 | 29,169 | 3,796.50 | 911.53 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 271,664 | 179,345 | 8,489.50 | 5,604.53 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 266,952 | 174,633 | 266,952 | 174,633 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 266,667 | 174,348 | 266,667 | 174,348 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,612,329 | 50,520,010 | 506.12 | 505.20 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 282,120 | 189,801 | 8,816.25 | 5,931.28 |
| deque | retained | 100,000 | len | 1 / call | 1 | 104,458 | 12,139 | 104,458 | 12,139 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 658,527 | 562,960 | 20,578.97 | 17,592.50 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 269,980 | 174,413 | 269,980 | 174,413 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 420,560 | 324,993 | 13,142.50 | 10,156.03 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 190,010 | 94,443 | 190,010 | 94,443 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 595,593,508 | 576,890,164 | 5,955.94 | 5,768.90 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 665,876 | 570,309 | 20,808.62 | 17,822.16 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 349,721 | 254,154 | 349,721 | 254,154 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 586,272 | 490,705 | 18,321 | 15,334.53 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 189,731 | 94,164 | 189,731 | 94,164 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 105,715 | 13,396 | 105,715 | 13,396 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 271,857 | 179,538 | 8,495.53 | 5,610.56 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 188,224 | 95,905 | 23,528 | 11,988.12 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 375,633 | 280,066 | 1,467.32 | 1,094.01 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 283,324 | 187,757 | 8,853.88 | 5,867.41 |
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
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 493,925 | 398,028 | 15,435.16 | 12,438.38 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 350,838 | 254,941 | 350,838 | 254,941 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 494,609 | 398,712 | 15,456.53 | 12,459.75 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 350,988 | 255,091 | 350,988 | 255,091 |
| deque | stable | 100 | populate | 100 / entry | 1 | 829,639 | 734,016 | 8,296.39 | 7,340.16 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 496,254 | 400,388 | 15,507.94 | 12,512.12 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 350,502 | 254,605 | 350,502 | 254,605 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 496,650 | 400,784 | 15,520.31 | 12,524.50 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 350,512 | 254,615 | 350,512 | 254,615 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 186,682 | 94,033 | 186,682 | 94,033 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 194,274 | 101,517 | 6,071.06 | 3,172.41 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 190,781 | 98,018 | 23,847.62 | 12,252.25 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 390,077 | 294,180 | 3,900.77 | 2,941.80 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 359,867 | 263,970 | 11,245.84 | 8,249.06 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 350,441 | 254,544 | 350,441 | 254,544 |
| deque | stable | 10,000 | back | 1 / entry | 1 | 186,993 | 94,344 | 186,993 | 94,344 |
| deque | stable | 10,000 | front | 1 / entry | 1 | 186,967 | 94,318 | 186,967 | 94,318 |
| deque | stable | 10,000 | get_hit_batch32 | 32 / entry | 1 | 353,874 | 261,343 | 11,058.56 | 8,166.97 |
| deque | stable | 10,000 | get_hit_single | 1 / entry | 1 | 187,679 | 95,030 | 187,679 | 95,030 |
| deque | stable | 10,000 | get_miss_single | 1 / entry | 1 | 185,720 | 93,071 | 185,720 | 93,071 |
| deque | stable | 10,000 | is_empty | 1 / call | 1 | 185,506 | 92,857 | 185,506 | 92,857 |
| deque | stable | 10,000 | iter_all_false | 5,001 / entry | 1 | 3,339,132 | 3,246,483 | 667.69 | 649.17 |
| deque | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,410,019 | 6,317,370 | 641.00 | 631.74 |
| deque | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,339,125 | 3,246,476 | 667.69 | 649.17 |
| deque | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,410,012 | 6,317,363 | 641.00 | 631.74 |
| deque | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,339,389 | 3,246,757 | 667.74 | 649.22 |
| deque | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,410,276 | 6,317,644 | 641.03 | 631.76 |
| deque | stable | 10,000 | iter_from_end | 1 / call | 1 | 186,302 | 93,653 | 186,302 | 93,653 |
| deque | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 286,388 | 193,739 | 8,949.62 | 6,054.34 |
| deque | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,319,284 | 6,226,635 | 631.93 | 622.66 |
| deque | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 205,695 | 113,046 | 6,427.97 | 3,532.69 |
| deque | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 275,886 | 183,123 | 8,621.44 | 5,722.59 |
| deque | stable | 10,000 | iter_remaining | 1 / call | 1 | 187,381 | 94,732 | 187,381 | 94,732 |
| deque | stable | 10,000 | iter_size_hint | 1 / call | 1 | 187,216 | 94,558 | 187,216 | 94,558 |
| deque | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,210,006 | 6,117,357 | 621.00 | 611.74 |
| deque | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 285,789 | 193,140 | 8,930.91 | 6,035.62 |
| deque | stable | 10,000 | len | 1 / call | 1 | 185,513 | 92,864 | 185,513 | 92,864 |
| deque | stable | 10,000 | pop_back_batch32 | 32 / entry | 1 | 655,592 | 559,695 | 20,487.25 | 17,490.47 |
| deque | stable | 10,000 | pop_back_single | 1 / entry | 1 | 350,958 | 255,061 | 350,958 | 255,061 |
| deque | stable | 10,000 | pop_front_batch32 | 32 / entry | 1 | 497,301 | 401,404 | 15,540.66 | 12,543.88 |
| deque | stable | 10,000 | pop_front_single | 1 / entry | 1 | 350,988 | 255,091 | 350,988 | 255,091 |
| deque | stable | 10,000 | populate | 10,000 / entry | 20 | 55,750,801 | 53,835,823 | 5,575.08 | 5,383.58 |
| deque | stable | 10,000 | push_back_batch32 | 32 / entry | 1 | 656,662 | 560,765 | 20,520.69 | 17,523.91 |
| deque | stable | 10,000 | push_back_single | 1 / entry | 1 | 519,425 | 423,528 | 519,425 | 423,528 |
| deque | stable | 10,000 | push_front_batch32 | 32 / entry | 1 | 657,058 | 561,161 | 20,533.06 | 17,536.28 |
| deque | stable | 10,000 | push_front_single | 1 / entry | 1 | 350,512 | 254,615 | 350,512 | 254,615 |
| deque | stable | 10,000 | read_page_end | 1 / call | 1 | 186,682 | 94,033 | 186,682 | 94,033 |
| deque | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 276,079 | 183,316 | 8,627.47 | 5,728.62 |
| deque | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 190,667 | 98,018 | 23,833.38 | 12,252.25 |
| deque | stable | 10,000 | truncate_front_budget256 | 256 / entry | 1 | 443,975 | 348,078 | 1,734.28 | 1,359.68 |
| deque | stable | 10,000 | truncate_front_budget32 | 32 / entry | 1 | 362,348 | 266,451 | 11,323.38 | 8,326.59 |
| deque | stable | 10,000 | truncate_front_single | 1 / entry | 1 | 350,441 | 254,544 | 350,441 | 254,544 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 186,993 | 94,344 | 186,993 | 94,344 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 186,967 | 94,318 | 186,967 | 94,318 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 922,094 | 829,563 | 28,815.44 | 25,923.84 |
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
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 735,926 | 640,029 | 22,997.69 | 20,000.91 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 350,958 | 255,061 | 350,958 | 255,061 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 577,635 | 481,738 | 18,051.09 | 15,054.31 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 350,988 | 255,091 | 350,988 | 255,091 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 595,662,906 | 576,894,882 | 5,956.63 | 5,768.95 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 656,974 | 561,077 | 20,530.44 | 17,533.66 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 510,502 | 414,605 | 510,502 | 414,605 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 657,370 | 561,473 | 20,542.81 | 17,546.03 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 350,512 | 254,615 | 350,512 | 254,615 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 186,682 | 94,033 | 186,682 | 94,033 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 274,446 | 181,683 | 8,576.44 | 5,677.59 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 190,667 | 98,018 | 23,833.38 | 12,252.25 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 526,647 | 430,750 | 2,057.21 | 1,682.62 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 442,682 | 346,785 | 13,833.81 | 10,837.03 |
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
| history-ring | retained | 100 | populate | 100 / entry | 1 | 652,934 | 557,459 | 6,529.34 | 5,574.59 |
| history-ring | retained | 100 | push_overwrite_batch32 | 32 / entry | 1 | 340,672 | 245,079 | 10,646 | 7,658.72 |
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
| history-ring | retained | 10,000 | populate | 10,000 / entry | 20 | 50,911,845 | 49,002,279 | 5,091.18 | 4,900.23 |
| history-ring | retained | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 504,216 | 408,737 | 15,756.75 | 12,773.03 |
| history-ring | retained | 10,000 | push_overwrite_single | 1 / entry | 1 | 359,841 | 264,217 | 359,841 | 264,217 |
| history-ring | retained | 10,000 | read_page_end | 1 / call | 1 | 105,727 | 13,408 | 105,727 | 13,408 |
| history-ring | retained | 10,000 | read_page_middle32 | 32 / entry | 1 | 191,945 | 99,626 | 5,998.28 | 3,113.31 |
| history-ring | retained | 10,000 | read_page_tail32 | 8 / entry | 1 | 188,233 | 95,914 | 23,529.12 | 11,989.25 |
| history-ring | retained | 100,000 | capacity | 1 / call | 1 | 104,503 | 12,184 | 104,503 | 12,184 |
| history-ring | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,408,755 | 1,316,554 | 44,023.59 | 41,142.31 |
| history-ring | retained | 100,000 | get_hit_single | 1 / entry | 1 | 267,144 | 174,825 | 267,144 | 174,825 |
| history-ring | retained | 100,000 | get_miss_single | 1 / entry | 1 | 104,670 | 12,351 | 104,670 | 12,351 |
| history-ring | retained | 100,000 | is_empty | 1 / call | 1 | 104,451 | 12,132 | 104,451 | 12,132 |
| history-ring | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,269,946 | 26,177,627 | 525.39 | 523.54 |
| history-ring | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,512,374 | 52,420,055 | 525.12 | 524.20 |
| history-ring | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,269,939 | 26,177,620 | 525.39 | 523.54 |
| history-ring | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,512,367 | 52,420,048 | 525.12 | 524.20 |
| history-ring | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,270,196 | 26,177,894 | 525.39 | 523.55 |
| history-ring | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,512,624 | 52,420,322 | 525.13 | 524.20 |
| history-ring | retained | 100,000 | iter_from_end | 1 / call | 1 | 105,358 | 13,039 | 105,358 | 13,039 |
| history-ring | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 282,710 | 190,391 | 8,834.69 | 5,949.72 |
| history-ring | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,611,471 | 51,519,152 | 516.11 | 515.19 |
| history-ring | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 121,320 | 29,001 | 3,791.25 | 906.28 |
| history-ring | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 271,692 | 179,373 | 8,490.38 | 5,605.41 |
| history-ring | retained | 100,000 | iter_remaining | 1 / call | 1 | 266,983 | 174,664 | 266,983 | 174,664 |
| history-ring | retained | 100,000 | iter_size_hint | 1 / call | 1 | 266,698 | 174,379 | 266,698 | 174,379 |
| history-ring | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,512,354 | 50,420,035 | 505.12 | 504.20 |
| history-ring | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 282,129 | 189,810 | 8,816.53 | 5,931.56 |
| history-ring | retained | 100,000 | len | 1 / call | 1 | 104,458 | 12,139 | 104,458 | 12,139 |
| history-ring | retained | 100,000 | next_sequence | 1 / call | 1 | 104,450 | 12,131 | 104,450 | 12,131 |
| history-ring | retained | 100,000 | oldest_sequence | 1 / call | 1 | 104,459 | 12,140 | 104,459 | 12,140 |
| history-ring | retained | 100,000 | populate | 100,000 / entry | 196 | 539,179,245 | 520,465,561 | 5,391.79 | 5,204.66 |
| history-ring | retained | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 665,038 | 569,559 | 20,782.44 | 17,798.72 |
| history-ring | retained | 100,000 | push_overwrite_single | 1 / entry | 1 | 349,860 | 254,236 | 349,860 | 254,236 |
| history-ring | retained | 100,000 | read_page_end | 1 / call | 1 | 105,727 | 13,408 | 105,727 | 13,408 |
| history-ring | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 271,866 | 179,547 | 8,495.81 | 5,610.84 |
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
| history-ring | stable | 100 | populate | 100 / entry | 1 | 779,183 | 683,378 | 7,791.83 | 6,833.78 |
| history-ring | stable | 100 | push_overwrite_batch32 | 32 / entry | 1 | 491,029 | 395,106 | 15,344.66 | 12,347.06 |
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
| history-ring | stable | 10,000 | iter_all_true | 10,000 / entry | 1 | 6,400,051 | 6,307,402 | 640.01 | 630.74 |
| history-ring | stable | 10,000 | iter_any_hit | 5,001 / entry | 1 | 3,334,156 | 3,241,507 | 666.70 | 648.17 |
| history-ring | stable | 10,000 | iter_any_miss | 10,000 / entry | 1 | 6,400,044 | 6,307,395 | 640.00 | 630.74 |
| history-ring | stable | 10,000 | iter_find_middle | 5,001 / entry | 1 | 3,334,413 | 3,241,781 | 666.75 | 648.23 |
| history-ring | stable | 10,000 | iter_find_miss | 10,000 / entry | 1 | 6,400,301 | 6,307,669 | 640.03 | 630.77 |
| history-ring | stable | 10,000 | iter_from_end | 1 / call | 1 | 186,325 | 93,676 | 186,325 | 93,676 |
| history-ring | stable | 10,000 | iter_from_middle32 | 32 / entry | 1 | 286,379 | 193,730 | 8,949.34 | 6,054.06 |
| history-ring | stable | 10,000 | iter_full | 10,000 / entry | 1 | 6,309,148 | 6,216,499 | 630.91 | 621.65 |
| history-ring | stable | 10,000 | iter_prefix32 | 32 / entry | 1 | 205,527 | 112,878 | 6,422.72 | 3,527.44 |
| history-ring | stable | 10,000 | iter_read_page32 | 32 / entry | 1 | 275,915 | 183,152 | 8,622.34 | 5,723.50 |
| history-ring | stable | 10,000 | iter_remaining | 1 / call | 1 | 187,412 | 94,763 | 187,412 | 94,763 |
| history-ring | stable | 10,000 | iter_size_hint | 1 / call | 1 | 187,247 | 94,589 | 187,247 | 94,589 |
| history-ring | stable | 10,000 | iter_try_fold_full | 10,000 / entry | 1 | 6,200,031 | 6,107,382 | 620.00 | 610.74 |
| history-ring | stable | 10,000 | iter_try_next32 | 32 / entry | 1 | 285,798 | 193,149 | 8,931.19 | 6,035.91 |
| history-ring | stable | 10,000 | len | 1 / call | 1 | 185,513 | 92,864 | 185,513 | 92,864 |
| history-ring | stable | 10,000 | next_sequence | 1 / call | 1 | 185,505 | 92,856 | 185,505 | 92,856 |
| history-ring | stable | 10,000 | oldest_sequence | 1 / call | 1 | 185,514 | 92,865 | 185,514 | 92,865 |
| history-ring | stable | 10,000 | populate | 10,000 / entry | 20 | 50,115,234 | 48,199,068 | 5,011.52 | 4,819.91 |
| history-ring | stable | 10,000 | push_overwrite_batch32 | 32 / entry | 1 | 653,974 | 558,165 | 20,436.69 | 17,442.66 |
| history-ring | stable | 10,000 | push_overwrite_single | 1 / entry | 1 | 519,521 | 423,567 | 519,521 | 423,567 |
| history-ring | stable | 10,000 | read_page_end | 1 / call | 1 | 186,694 | 94,045 | 186,694 | 94,045 |
| history-ring | stable | 10,000 | read_page_middle32 | 32 / entry | 1 | 276,089 | 183,326 | 8,627.78 | 5,728.94 |
| history-ring | stable | 10,000 | read_page_tail32 | 8 / entry | 1 | 190,676 | 98,027 | 23,834.50 | 12,253.38 |
| history-ring | stable | 100,000 | capacity | 1 / call | 1 | 185,558 | 92,909 | 185,558 | 92,909 |
| history-ring | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 922,402 | 829,871 | 28,825.06 | 25,933.47 |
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
| history-ring | stable | 100,000 | populate | 100,000 / entry | 196 | 539,248,680 | 520,470,316 | 5,392.49 | 5,204.70 |
| history-ring | stable | 100,000 | push_overwrite_batch32 | 32 / entry | 1 | 734,620 | 638,811 | 22,956.88 | 19,962.84 |
| history-ring | stable | 100,000 | push_overwrite_single | 1 / entry | 1 | 510,641 | 414,687 | 510,641 | 414,687 |
| history-ring | stable | 100,000 | read_page_end | 1 / call | 1 | 186,694 | 94,045 | 186,694 | 94,045 |
| history-ring | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 274,455 | 181,692 | 8,576.72 | 5,677.88 |
| history-ring | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 190,676 | 98,027 | 23,834.50 | 12,253.38 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 124,342 | 32,023 | 124,342 | 32,023 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 198,860 | 106,541 | 1,988.60 | 1,065.41 |
| map | retained | 100 | any_first | 1 / entries | 1 | 124,369 | 32,050 | 124,369 | 32,050 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 199,779 | 107,460 | 1,997.79 | 1,074.60 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 5,402,627 | 5,307,141 | 54,026.27 | 53,071.41 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 1,808,597 | 1,713,111 | 56,518.66 | 53,534.72 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 150,267 | 57,948 | 6,010.68 | 2,317.92 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 110,097 | 17,778 | 110,097 | 17,778 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 113,148 | 20,829 | 113,148 | 20,829 |
| map | retained | 100 | copied | 100 / entries | 1 | 5,018,814 | 4,921,429 | 50,188.14 | 49,214.29 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,963,091 | 4,867,605 | 49,630.91 | 48,676.05 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 134,400 | 42,081 | 5,376 | 1,683.24 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 144,119 | 51,800 | 5,764.76 | 2,072 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 223,106 | 127,620 | 223,106 | 127,620 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 126,061 | 30,575 | 126,061 | 30,575 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,373,985 | 1,278,499 | 42,937.03 | 39,953.09 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,382,270 | 1,286,784 | 43,195.94 | 40,212 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,717,462 | 1,621,976 | 53,670.69 | 50,686.75 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,640,781 | 2,543,396 | 26,407.81 | 25,433.96 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,583,208 | 2,487,722 | 25,832.08 | 24,877.22 |
| map | retained | 100 | find_first | 1 / entries | 1 | 124,359 | 32,040 | 124,359 | 32,040 |
| map | retained | 100 | find_last | 100 / entries | 1 | 199,515 | 107,196 | 1,995.15 | 1,071.96 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 159,428 | 67,109 | 3,126.04 | 1,315.86 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 199,662 | 107,343 | 1,996.62 | 1,073.43 |
| map | retained | 100 | first | 1 / calls | 1 | 124,859 | 32,540 | 124,859 | 32,540 |
| map | retained | 100 | fold | 100 / entries | 1 | 207,686 | 115,367 | 2,076.86 | 1,153.67 |
| map | retained | 100 | for_each | 100 / entries | 1 | 199,846 | 107,527 | 1,998.46 | 1,075.27 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,843,759 | 4,746,387 | 48,437.59 | 47,463.87 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 349,255 | 256,936 | 10,914.22 | 8,029.25 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 110,553 | 18,234 | 110,553 | 18,234 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 110,393 | 18,074 | 110,393 | 18,074 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 113,068 | 20,749 | 113,068 | 20,749 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 113,211 | 20,892 | 113,211 | 20,892 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 218,739 | 123,253 | 218,739 | 123,253 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 222,279 | 126,793 | 222,279 | 126,793 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 104,532 | 12,213 | 104,532 | 12,213 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 144,286 | 51,967 | 5,771.44 | 2,078.68 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 201,604 | 109,285 | 2,016.04 | 1,092.85 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 144,358 | 52,039 | 4,511.19 | 1,626.22 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 150,955 | 58,636 | 4,717.34 | 1,832.38 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 212,200 | 119,881 | 2,122 | 1,198.81 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 155,220 | 62,901 | 4,850.62 | 1,965.66 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 168,851 | 76,532 | 1,688.51 | 765.32 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 132,461 | 40,142 | 4,139.41 | 1,254.44 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 141,683 | 49,364 | 5,667.32 | 1,974.56 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 135,485 | 43,166 | 5,419.40 | 1,726.64 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 177,607 | 85,288 | 1,776.07 | 852.88 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 141,565 | 49,246 | 4,423.91 | 1,538.94 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 135,429 | 43,110 | 5,417.16 | 1,724.40 |
| map | retained | 100 | last | 1 / calls | 1 | 130,728 | 38,409 | 130,728 | 38,409 |
| map | retained | 100 | len | 1 / calls | 1 | 104,530 | 12,211 | 104,530 | 12,211 |
| map | retained | 100 | new | 1 / calls | 1 | 258,897 | 161,539 | 258,897 | 161,539 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 228,992 | 133,506 | 228,992 | 133,506 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 221,324 | 125,838 | 221,324 | 125,838 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,805,216 | 4,710,058 | 48,052.16 | 47,100.58 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 218,044 | 122,558 | 218,044 | 122,558 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 221,584 | 126,098 | 221,584 | 126,098 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 156,041 | 63,722 | 6,241.64 | 2,548.88 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 149,115 | 56,796 | 5,964.60 | 2,271.84 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 141,952 | 49,633 | 5,678.08 | 1,985.32 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 135,255 | 42,936 | 5,410.20 | 1,717.44 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 154,907 | 62,588 | 6,196.28 | 2,503.52 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 148,156 | 55,837 | 5,926.24 | 2,233.48 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 309,176 | 213,690 | 309,176 | 213,690 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 126,026 | 30,540 | 126,026 | 30,540 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 223,063 | 127,577 | 223,063 | 127,577 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 126,010 | 30,524 | 126,010 | 30,524 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,375,743 | 4,280,257 | 43,757.43 | 42,802.57 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 993,969 | 898,483 | 31,061.53 | 28,077.59 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 138,598 | 46,279 | 4,331.19 | 1,446.22 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 150,723 | 58,404 | 4,710.09 | 1,825.12 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 138,112 | 45,793 | 4,316 | 1,431.03 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 138,102 | 45,783 | 4,315.69 | 1,430.72 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 149,835 | 57,516 | 4,682.34 | 1,797.38 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 149,694 | 57,375 | 4,677.94 | 1,792.97 |
| map | retained | 100 | storage | 1 / calls | 1 | 103,045 | 10,726 | 103,045 | 10,726 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 219,160 | 123,674 | 219,160 | 123,674 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 222,301 | 126,815 | 222,301 | 126,815 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 309,618 | 214,132 | 309,618 | 214,132 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 126,024 | 30,538 | 126,024 | 30,538 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 309,584 | 214,098 | 309,584 | 214,098 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 126,033 | 30,547 | 126,033 | 30,547 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,717,658 | 1,622,172 | 53,676.81 | 50,692.88 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 299,752 | 207,433 | 2,997.52 | 2,074.33 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 176,002 | 83,683 | 5,500.06 | 2,615.09 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 133,921 | 41,602 | 5,356.84 | 1,664.08 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 143,793 | 51,474 | 5,751.72 | 2,058.96 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 223,114 | 127,628 | 223,114 | 127,628 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 240,797 | 145,311 | 240,797 | 145,311 |
| map | retained | 100 | values_full | 100 / entries | 1 | 200,670 | 108,351 | 2,006.70 | 1,083.51 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 143,764 | 51,445 | 4,492.62 | 1,607.66 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 143,646 | 51,327 | 5,745.84 | 2,053.08 |
| map | retained | 10,000 | all_false_first | 1 / entries | 1 | 203,683 | 111,364 | 203,683 | 111,364 |
| map | retained | 10,000 | all_true_full | 10,000 / entries | 1 | 9,728,995 | 9,636,676 | 972.90 | 963.67 |
| map | retained | 10,000 | any_first | 1 / entries | 1 | 203,710 | 111,391 | 203,710 | 111,391 |
| map | retained | 10,000 | any_miss_full | 10,000 / entries | 1 | 9,819,014 | 9,726,695 | 981.90 | 972.67 |
| map | retained | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 974,280,206 | 973,325,346 | 97,428.02 | 97,332.53 |
| map | retained | 10,000 | clear_budget32 | 32 / entries | 1 | 4,687,263 | 4,591,777 | 146,476.97 | 143,493.03 |
| map | retained | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 642,496 | 550,177 | 20,078 | 17,193.03 |
| map | retained | 10,000 | contains_key_hit | 1 / entries | 1 | 354,972 | 262,657 | 354,972 | 262,657 |
| map | retained | 10,000 | contains_key_miss | 1 / entries | 1 | 352,519 | 260,204 | 352,519 | 260,204 |
| map | retained | 10,000 | copied | 10,000 / entries | 1 | 565,085,323 | 564,987,944 | 56,508.53 | 56,498.79 |
| map | retained | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 583,778,600 | 582,823,740 | 58,377.86 | 58,282.37 |
| map | retained | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 463,135 | 370,816 | 14,472.97 | 11,588 |
| map | retained | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 636,212 | 543,893 | 19,881.62 | 16,996.66 |
| map | retained | 10,000 | edit_hit_single | 1 / entries | 1 | 704,329 | 608,843 | 704,329 | 608,843 |
| map | retained | 10,000 | edit_miss_single | 1 / entries | 1 | 369,957 | 274,471 | 369,957 | 274,471 |
| map | retained | 10,000 | extend_existing32 | 32 / entries | 1 | 3,445,021 | 3,349,535 | 107,656.91 | 104,672.97 |
| map | retained | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,161,543 | 2,066,057 | 67,548.22 | 64,564.28 |
| map | retained | 10,000 | extend_new32 | 32 / entries | 1 | 2,513,831 | 2,418,345 | 78,557.22 | 75,573.28 |
| map | retained | 10,000 | filter_map_half | 10,000 / entries | 1 | 282,962,662 | 282,865,283 | 28,296.27 | 28,286.53 |
| map | retained | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 296,695,251 | 295,740,391 | 29,669.53 | 29,574.04 |
| map | retained | 10,000 | find_first | 1 / entries | 1 | 203,700 | 111,381 | 203,700 | 111,381 |
| map | retained | 10,000 | find_last | 10,000 / entries | 1 | 9,808,850 | 9,716,531 | 980.88 | 971.65 |
| map | retained | 10,000 | find_middle | 5,001 / entries | 1 | 5,447,360 | 5,355,041 | 1,089.25 | 1,070.79 |
| map | retained | 10,000 | find_miss_full | 10,000 / entries | 1 | 9,808,997 | 9,716,678 | 980.90 | 971.67 |
| map | retained | 10,000 | first | 1 / calls | 1 | 204,200 | 111,881 | 204,200 | 111,881 |
| map | retained | 10,000 | fold | 10,000 / entries | 1 | 10,628,812 | 10,536,493 | 1,062.88 | 1,053.65 |
| map | retained | 10,000 | for_each | 10,000 / entries | 1 | 9,898,272 | 9,805,953 | 989.83 | 980.60 |
| map | retained | 10,000 | from_iter | 10,000 / entries | 1 | 565,431,256 | 565,333,877 | 56,543.13 | 56,533.39 |
| map | retained | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,357,545 | 1,265,226 | 42,423.28 | 39,538.31 |
| map | retained | 10,000 | get_hit_single | 1 / entries | 1 | 435,180 | 342,861 | 435,180 | 342,861 |
| map | retained | 10,000 | get_key_value_hit | 1 / entries | 1 | 435,263 | 342,948 | 435,263 | 342,948 |
| map | retained | 10,000 | get_key_value_miss | 1 / entries | 1 | 352,434 | 260,119 | 352,434 | 260,119 |
| map | retained | 10,000 | get_miss_single | 1 / entries | 1 | 352,334 | 260,015 | 352,334 | 260,015 |
| map | retained | 10,000 | insert_existing_single | 1 / entries | 1 | 702,199 | 606,713 | 702,199 | 606,713 |
| map | retained | 10,000 | insert_new_single | 1 / entries | 1 | 709,038 | 613,552 | 709,038 | 613,552 |
| map | retained | 10,000 | is_empty | 1 / calls | 1 | 104,541 | 12,222 | 104,541 | 12,222 |
| map | retained | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 636,435 | 544,116 | 19,888.59 | 17,003.62 |
| map | retained | 10,000 | iter_full | 10,000 / entries | 1 | 10,018,830 | 9,926,511 | 1,001.88 | 992.65 |
| map | retained | 10,000 | iter_prefix32 | 32 / entries | 1 | 313,489 | 221,170 | 9,796.53 | 6,911.56 |
| map | retained | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 615,985 | 523,666 | 19,249.53 | 16,364.56 |
| map | retained | 10,000 | iter_rev_full | 10,000 / entries | 1 | 10,577,599 | 10,485,280 | 1,057.76 | 1,048.53 |
| map | retained | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 618,867 | 526,548 | 19,339.59 | 16,454.62 |
| map | retained | 10,000 | keys_full | 10,000 / entries | 1 | 6,931,120 | 6,838,801 | 693.11 | 683.88 |
| map | retained | 10,000 | keys_prefix32 | 32 / entries | 1 | 300,300 | 207,981 | 9,384.38 | 6,499.41 |
| map | retained | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 530,546 | 438,231 | 16,579.56 | 13,694.72 |
| map | retained | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 464,500 | 372,185 | 14,515.62 | 11,630.78 |
| map | retained | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,379,279 | 7,286,960 | 737.93 | 728.70 |
| map | retained | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 445,539 | 353,220 | 13,923.09 | 11,038.12 |
| map | retained | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 464,481 | 372,162 | 14,515.03 | 11,630.06 |
| map | retained | 10,000 | last | 1 / calls | 1 | 439,487 | 347,168 | 439,487 | 347,168 |
| map | retained | 10,000 | len | 1 / calls | 1 | 104,539 | 12,220 | 104,539 | 12,220 |
| map | retained | 10,000 | new | 1 / calls | 1 | 258,895 | 161,530 | 258,895 | 161,530 |
| map | retained | 10,000 | pop_first | 1 / entries | 1 | 306,480 | 210,994 | 306,480 | 210,994 |
| map | retained | 10,000 | pop_last | 1 / entries | 1 | 543,917 | 448,431 | 543,917 | 448,431 |
| map | retained | 10,000 | populate | 10,000 / entry | 20 | 568,675,567 | 566,741,590 | 56,867.56 | 56,674.16 |
| map | retained | 10,000 | put_existing_single | 1 / entries | 1 | 701,504 | 606,018 | 701,504 | 606,018 |
| map | retained | 10,000 | put_new_single | 1 / entries | 1 | 708,343 | 612,857 | 708,343 | 612,857 |
| map | retained | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 708,724 | 616,409 | 22,147.62 | 19,262.78 |
| map | retained | 10,000 | range_seek75_page32 | 32 / entries | 1 | 641,811 | 549,492 | 20,056.59 | 17,171.62 |
| map | retained | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 530,683 | 438,368 | 16,583.84 | 13,699 |
| map | retained | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 463,892 | 371,577 | 14,496.62 | 11,611.78 |
| map | retained | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 707,312 | 614,997 | 22,103.50 | 19,218.66 |
| map | retained | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 640,479 | 548,164 | 20,014.97 | 17,130.12 |
| map | retained | 10,000 | remove_hit_single | 1 / entries | 1 | 540,815 | 445,329 | 540,815 | 445,329 |
| map | retained | 10,000 | remove_miss_single | 1 / entries | 1 | 370,215 | 274,729 | 370,215 | 274,729 |
| map | retained | 10,000 | replace_hit_single | 1 / entries | 1 | 704,286 | 608,800 | 704,286 | 608,800 |
| map | retained | 10,000 | replace_miss_single | 1 / entries | 1 | 369,906 | 274,420 | 369,906 | 274,420 |
| map | retained | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 792,036,419 | 791,081,559 | 79,203.64 | 79,108.16 |
| map | retained | 10,000 | retain_budget32 | 32 / entries | 1 | 2,679,730 | 2,584,244 | 83,741.56 | 80,757.62 |
| map | retained | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 442,784 | 350,465 | 13,837 | 10,952.03 |
| map | retained | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 616,402 | 524,083 | 19,262.56 | 16,377.59 |
| map | retained | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 442,298 | 349,979 | 13,821.81 | 10,936.84 |
| map | retained | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 442,288 | 349,969 | 13,821.50 | 10,936.53 |
| map | retained | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 614,865 | 522,546 | 19,214.53 | 16,329.56 |
| map | retained | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 615,373 | 523,054 | 19,230.41 | 16,345.44 |
| map | retained | 10,000 | storage | 1 / calls | 1 | 103,045 | 10,726 | 103,045 | 10,726 |
| map | retained | 10,000 | swap_existing_single | 1 / entries | 1 | 702,621 | 607,135 | 702,621 | 607,135 |
| map | retained | 10,000 | swap_new_single | 1 / entries | 1 | 709,061 | 613,575 | 709,061 | 613,575 |
| map | retained | 10,000 | take_entry_hit_single | 1 / entries | 1 | 621,244 | 525,758 | 621,244 | 525,758 |
| map | retained | 10,000 | take_entry_miss_single | 1 / entries | 1 | 370,223 | 274,737 | 370,223 | 274,737 |
| map | retained | 10,000 | take_hit_single | 1 / entries | 1 | 621,224 | 525,738 | 621,224 | 525,738 |
| map | retained | 10,000 | take_miss_single | 1 / entries | 1 | 370,223 | 274,737 | 370,223 | 274,737 |
| map | retained | 10,000 | try_extend_new32 | 32 / entries | 1 | 2,520,907 | 2,425,421 | 78,778.34 | 75,794.41 |
| map | retained | 10,000 | try_fold_full | 10,000 / entries | 1 | 19,799,178 | 19,706,859 | 1,979.92 | 1,970.69 |
| map | retained | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 345,133 | 252,814 | 10,785.41 | 7,900.44 |
| map | retained | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 462,627 | 370,308 | 14,457.09 | 11,572.12 |
| map | retained | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 635,659 | 543,340 | 19,864.34 | 16,979.38 |
| map | retained | 10,000 | upsert_existing_single | 1 / entries | 1 | 704,337 | 608,851 | 704,337 | 608,851 |
| map | retained | 10,000 | upsert_new_single | 1 / entries | 1 | 731,452 | 635,966 | 731,452 | 635,966 |
| map | retained | 10,000 | values_full | 10,000 / entries | 1 | 9,968,396 | 9,876,077 | 996.84 | 987.61 |
| map | retained | 10,000 | values_prefix32 | 32 / entries | 1 | 312,895 | 220,576 | 9,777.97 | 6,893 |
| map | retained | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 635,722 | 543,403 | 19,866.31 | 16,981.34 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 202,513 | 110,194 | 202,513 | 110,194 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,321,303 | 95,228,984 | 953.21 | 952.29 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 202,540 | 110,221 | 202,540 | 110,221 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,221,322 | 96,129,003 | 962.21 | 961.29 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 11,523,631,156 | 11,514,273,528 | 115,236.31 | 115,142.74 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 4,987,569 | 4,892,083 | 155,861.53 | 152,877.59 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 808,011 | 715,692 | 25,250.34 | 22,365.38 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 361,015 | 268,700 | 361,015 | 268,700 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 354,099 | 261,784 | 354,099 | 261,784 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,748,899,290 | 5,748,801,911 | 57,488.99 | 57,488.02 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,321,411,498 | 6,312,053,870 | 63,214.11 | 63,120.54 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 547,729 | 455,410 | 17,116.53 | 14,231.56 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 800,930 | 708,611 | 25,029.06 | 22,144.09 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 719,409 | 623,923 | 719,409 | 623,923 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 366,960 | 271,474 | 366,960 | 271,474 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,073,521 | 8,978,035 | 283,547.53 | 280,563.59 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,310,850 | 2,215,364 | 72,214.06 | 69,230.12 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 3,073,982 | 2,978,496 | 96,061.94 | 93,078 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,911,365,257 | 2,911,267,878 | 29,113.65 | 29,112.68 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,442,730,840 | 3,433,373,212 | 34,427.31 | 34,333.73 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 202,530 | 110,211 | 202,530 | 110,211 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,121,158 | 96,028,839 | 961.21 | 960.29 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,524,803 | 52,432,484 | 1,050.48 | 1,048.63 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,121,305 | 96,028,986 | 961.21 | 960.29 |
| map | retained | 100,000 | first | 1 / calls | 1 | 203,030 | 110,711 | 203,030 | 110,711 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,321,120 | 104,228,801 | 1,043.21 | 1,042.29 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,020,580 | 96,928,261 | 970.21 | 969.28 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,752,675,440 | 5,752,578,061 | 57,526.75 | 57,525.78 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,554,765 | 4,462,446 | 142,336.41 | 139,451.44 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 441,223 | 348,904 | 441,223 | 348,904 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 441,306 | 348,991 | 441,306 | 348,991 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 354,014 | 261,699 | 354,014 | 261,699 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 353,914 | 261,595 | 353,914 | 261,595 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 718,047 | 622,561 | 718,047 | 622,561 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 703,601 | 608,115 | 703,601 | 608,115 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 104,541 | 12,222 | 104,541 | 12,222 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 801,153 | 708,834 | 25,036.03 | 22,151.06 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,221,138 | 98,128,819 | 982.21 | 981.29 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 383,298 | 290,979 | 11,978.06 | 9,093.09 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 717,539 | 625,220 | 22,423.09 | 19,538.12 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 103,640,137 | 103,547,818 | 1,036.40 | 1,035.48 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 652,978 | 560,659 | 20,405.56 | 17,520.59 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,427,060 | 67,334,741 | 674.27 | 673.35 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 291,760 | 199,441 | 9,117.50 | 6,232.53 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 632,959 | 540,644 | 19,779.97 | 16,895.12 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 548,552 | 456,237 | 17,142.25 | 14,257.41 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 71,759,213 | 71,666,894 | 717.59 | 716.67 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 559,565 | 467,246 | 17,486.41 | 14,601.44 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 549,075 | 456,756 | 17,158.59 | 14,273.62 |
| map | retained | 100,000 | last | 1 / calls | 1 | 468,718 | 376,399 | 468,718 | 376,399 |
| map | retained | 100,000 | len | 1 / calls | 1 | 104,539 | 12,220 | 104,539 | 12,220 |
| map | retained | 100,000 | new | 1 / calls | 1 | 258,895 | 161,530 | 258,895 | 161,530 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 302,568 | 207,082 | 302,568 | 207,082 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 547,541 | 452,055 | 547,541 | 452,055 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 7,342,884,356 | 7,323,923,696 | 73,428.84 | 73,239.24 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 717,352 | 621,866 | 717,352 | 621,866 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 702,906 | 607,420 | 702,906 | 607,420 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 891,137 | 798,822 | 27,848.03 | 24,963.19 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 806,405 | 714,086 | 25,200.16 | 22,315.19 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 633,037 | 540,722 | 19,782.41 | 16,897.56 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 548,396 | 456,081 | 17,137.38 | 14,252.53 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 889,666 | 797,351 | 27,802.06 | 24,917.22 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 804,759 | 712,444 | 25,148.72 | 22,263.88 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 556,279 | 460,793 | 556,279 | 460,793 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 367,218 | 271,732 | 367,218 | 271,732 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 719,366 | 623,880 | 719,366 | 623,880 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 366,909 | 271,423 | 366,909 | 271,423 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 8,543,085,840 | 8,533,728,212 | 85,430.86 | 85,337.28 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,269,957 | 2,174,471 | 70,936.16 | 67,952.22 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 544,358 | 452,039 | 17,011.19 | 14,126.22 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 717,311 | 624,992 | 22,415.97 | 19,531 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 543,872 | 451,553 | 16,996 | 14,111.03 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 543,862 | 451,543 | 16,995.69 | 14,110.72 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 716,419 | 624,100 | 22,388.09 | 19,503.12 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 716,282 | 623,963 | 22,383.81 | 19,498.84 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 103,045 | 10,726 | 103,045 | 10,726 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 718,469 | 622,983 | 718,469 | 622,983 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 703,624 | 608,138 | 703,624 | 608,138 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 636,767 | 541,281 | 636,767 | 541,281 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 367,713 | 272,227 | 367,713 | 272,227 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 636,688 | 541,202 | 636,688 | 541,202 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 367,226 | 271,740 | 367,226 | 271,740 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,080,847 | 2,985,361 | 96,276.47 | 93,292.53 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,021,486 | 195,929,167 | 1,960.21 | 1,959.29 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 414,942 | 322,623 | 12,966.94 | 10,081.97 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 547,221 | 454,902 | 17,100.66 | 14,215.69 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 800,607 | 708,288 | 25,018.97 | 22,134 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 719,417 | 623,931 | 719,417 | 623,931 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 723,018 | 627,532 | 723,018 | 627,532 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,720,704 | 97,628,385 | 977.21 | 976.28 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 382,704 | 290,385 | 11,959.50 | 9,074.53 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 800,440 | 708,121 | 25,013.75 | 22,128.78 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 214,005 | 121,228 | 214,005 | 121,228 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 291,307 | 198,530 | 2,913.07 | 1,985.30 |
| map | stable | 100 | any_first | 1 / entries | 1 | 214,032 | 121,255 | 214,032 | 121,255 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 292,226 | 199,449 | 2,922.26 | 1,994.49 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 6,059,960 | 5,964,027 | 60,599.60 | 59,640.27 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 2,209,167 | 2,113,234 | 69,036.47 | 66,038.56 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 240,626 | 147,849 | 9,625.04 | 5,913.96 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 200,086 | 107,309 | 200,086 | 107,309 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 203,137 | 110,360 | 203,137 | 110,360 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,480,480 | 5,382,648 | 54,804.80 | 53,826.48 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,429,877 | 5,333,944 | 54,298.77 | 53,339.44 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 224,939 | 132,162 | 8,997.56 | 5,286.48 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 234,482 | 141,705 | 9,379.28 | 5,668.20 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 392,768 | 296,835 | 392,768 | 296,835 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 215,805 | 119,872 | 215,805 | 119,872 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,758,652 | 1,662,719 | 54,957.88 | 51,959.97 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,766,937 | 1,671,004 | 55,216.78 | 52,218.88 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,096,749 | 2,000,816 | 65,523.41 | 62,525.50 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,759,510 | 2,661,678 | 27,595.10 | 26,616.78 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,705,147 | 2,609,214 | 27,051.47 | 26,092.14 |
| map | stable | 100 | find_first | 1 / entries | 1 | 214,022 | 121,245 | 214,022 | 121,245 |
| map | stable | 100 | find_last | 100 / entries | 1 | 291,962 | 199,185 | 2,919.62 | 1,991.85 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 250,483 | 157,706 | 4,911.43 | 3,092.27 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 292,109 | 199,332 | 2,921.09 | 1,993.32 |
| map | stable | 100 | first | 1 / calls | 1 | 214,522 | 121,745 | 214,522 | 121,745 |
| map | stable | 100 | fold | 100 / entries | 1 | 300,133 | 207,356 | 3,001.33 | 2,073.56 |
| map | stable | 100 | for_each | 100 / entries | 1 | 292,293 | 199,516 | 2,922.93 | 1,995.16 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,279,064 | 5,181,245 | 52,790.64 | 51,812.45 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 684,293 | 591,516 | 21,384.16 | 18,484.88 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 200,412 | 107,635 | 200,412 | 107,635 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 200,486 | 107,709 | 200,486 | 107,709 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 203,057 | 110,280 | 203,057 | 110,280 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 202,966 | 110,189 | 202,966 | 110,189 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 388,297 | 292,364 | 388,297 | 292,364 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 391,837 | 295,904 | 391,837 | 295,904 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 185,583 | 92,925 | 185,583 | 92,925 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 234,649 | 141,872 | 9,385.96 | 5,674.88 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 294,051 | 201,274 | 2,940.51 | 2,012.74 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 234,717 | 141,940 | 7,334.91 | 4,435.62 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 241,318 | 148,541 | 7,541.19 | 4,641.91 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 304,647 | 211,870 | 3,046.47 | 2,118.70 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 245,579 | 152,802 | 7,674.34 | 4,775.06 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 261,738 | 168,961 | 2,617.38 | 1,689.61 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 222,996 | 130,219 | 6,968.62 | 4,069.34 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 232,456 | 139,679 | 9,298.24 | 5,587.16 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 226,258 | 133,481 | 9,050.32 | 5,339.24 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 270,494 | 177,717 | 2,704.94 | 1,777.17 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 232,100 | 139,323 | 7,253.12 | 4,353.84 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 225,968 | 133,191 | 9,038.72 | 5,327.64 |
| map | stable | 100 | last | 1 / calls | 1 | 220,583 | 127,806 | 220,583 | 127,806 |
| map | stable | 100 | len | 1 / calls | 1 | 185,581 | 92,923 | 185,581 | 92,923 |
| map | stable | 100 | new | 1 / calls | 1 | 416,447 | 318,645 | 416,447 | 318,645 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 398,747 | 302,814 | 398,747 | 302,814 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 391,075 | 295,142 | 391,075 | 295,142 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,313,742 | 5,218,126 | 53,137.42 | 52,181.26 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 387,602 | 291,669 | 387,602 | 291,669 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 391,142 | 295,209 | 391,142 | 295,209 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 250,236 | 157,459 | 10,009.44 | 6,298.36 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 243,076 | 150,299 | 9,723.04 | 6,011.96 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 232,725 | 139,948 | 9,309 | 5,597.92 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 226,028 | 133,251 | 9,041.12 | 5,330.04 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 249,102 | 156,325 | 9,964.08 | 6,253 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 242,351 | 149,574 | 9,694.04 | 5,982.96 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 485,924 | 389,991 | 485,924 | 389,991 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 215,770 | 119,837 | 215,770 | 119,837 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 392,725 | 296,792 | 392,725 | 296,792 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 215,754 | 119,821 | 215,754 | 119,821 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 5,075,160 | 4,979,227 | 50,751.60 | 49,792.27 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,280,609 | 1,184,676 | 40,019.03 | 37,021.12 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 229,137 | 136,360 | 7,160.53 | 4,261.25 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 241,086 | 148,309 | 7,533.94 | 4,634.66 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 228,651 | 135,874 | 7,145.34 | 4,246.06 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 228,641 | 135,864 | 7,145.03 | 4,245.75 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 240,198 | 147,421 | 7,506.19 | 4,606.91 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 240,057 | 147,280 | 7,501.78 | 4,602.50 |
| map | stable | 100 | storage | 1 / calls | 1 | 184,096 | 91,438 | 184,096 | 91,438 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 388,822 | 292,889 | 388,822 | 292,889 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 391,859 | 295,926 | 391,859 | 295,926 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 487,384 | 391,451 | 487,384 | 391,451 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 216,002 | 120,069 | 216,002 | 120,069 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 487,116 | 391,183 | 487,116 | 391,183 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 215,777 | 119,844 | 215,777 | 119,844 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,096,945 | 2,001,012 | 65,529.53 | 62,531.62 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 392,199 | 299,422 | 3,921.99 | 2,994.22 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 266,361 | 173,584 | 8,323.78 | 5,424.50 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 224,460 | 131,683 | 8,978.40 | 5,267.32 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 234,152 | 141,375 | 9,366.08 | 5,655 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 392,776 | 296,843 | 392,776 | 296,843 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 417,480 | 321,547 | 417,480 | 321,547 |
| map | stable | 100 | values_full | 100 / entries | 1 | 293,117 | 200,340 | 2,931.17 | 2,003.40 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 234,123 | 141,346 | 7,316.34 | 4,417.06 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 234,009 | 141,232 | 9,360.36 | 5,649.28 |
| map | stable | 10,000 | all_false_first | 1 / entries | 1 | 296,838 | 204,061 | 296,838 | 204,061 |
| map | stable | 10,000 | all_true_full | 10,000 / entries | 1 | 10,139,526 | 10,046,749 | 1,013.95 | 1,004.67 |
| map | stable | 10,000 | any_first | 1 / entries | 1 | 296,865 | 204,088 | 296,865 | 204,088 |
| map | stable | 10,000 | any_miss_full | 10,000 / entries | 1 | 10,229,545 | 10,136,768 | 1,022.95 | 1,013.68 |
| map | stable | 10,000 | clear_all_bounded1024 | 10,000 / entries | 10 | 1,091,667,912 | 1,090,708,582 | 109,166.79 | 109,070.86 |
| map | stable | 10,000 | clear_budget32 | 32 / entries | 1 | 5,303,735 | 5,207,802 | 165,741.72 | 162,743.81 |
| map | stable | 10,000 | collect_seek75_page32 | 32 / entries | 1 | 337,043 | 244,266 | 10,532.59 | 7,633.31 |
| map | stable | 10,000 | contains_key_hit | 1 / entries | 1 | 288,215 | 195,442 | 288,215 | 195,442 |
| map | stable | 10,000 | contains_key_miss | 1 / entries | 1 | 285,762 | 192,989 | 285,762 | 192,989 |
| map | stable | 10,000 | copied | 10,000 / entries | 1 | 661,098,970 | 661,001,122 | 66,109.90 | 66,100.11 |
| map | stable | 10,000 | copy_into_all_bounded1024 | 10,000 / entries | 10 | 680,033,321 | 679,073,991 | 68,003.33 | 67,907.40 |
| map | stable | 10,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 317,946 | 225,169 | 9,935.81 | 7,036.53 |
| map | stable | 10,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 330,759 | 237,982 | 10,336.22 | 7,436.94 |
| map | stable | 10,000 | edit_hit_single | 1 / entries | 1 | 717,479 | 621,546 | 717,479 | 621,546 |
| map | stable | 10,000 | edit_miss_single | 1 / entries | 1 | 303,189 | 207,256 | 303,189 | 207,256 |
| map | stable | 10,000 | extend_existing32 | 32 / entries | 1 | 3,941,304 | 3,845,371 | 123,165.75 | 120,167.84 |
| map | stable | 10,000 | extend_mixed32 | 32 / entries | 1 | 2,577,826 | 2,481,893 | 80,557.06 | 77,559.16 |
| map | stable | 10,000 | extend_new32 | 32 / entries | 1 | 3,006,596 | 2,910,663 | 93,956.12 | 90,958.22 |
| map | stable | 10,000 | filter_map_half | 10,000 / entries | 1 | 327,466,890 | 327,369,042 | 32,746.69 | 32,736.90 |
| map | stable | 10,000 | filter_map_into_all_bounded1024 | 10,000 / entries | 10 | 340,304,287 | 339,344,957 | 34,030.43 | 33,934.50 |
| map | stable | 10,000 | find_first | 1 / entries | 1 | 296,855 | 204,078 | 296,855 | 204,078 |
| map | stable | 10,000 | find_last | 10,000 / entries | 1 | 10,219,381 | 10,126,604 | 1,021.94 | 1,012.66 |
| map | stable | 10,000 | find_middle | 5,001 / entries | 1 | 5,697,811 | 5,605,034 | 1,139.33 | 1,120.78 |
| map | stable | 10,000 | find_miss_full | 10,000 / entries | 1 | 10,219,528 | 10,126,751 | 1,021.95 | 1,012.68 |
| map | stable | 10,000 | first | 1 / calls | 1 | 297,355 | 204,578 | 297,355 | 204,578 |
| map | stable | 10,000 | fold | 10,000 / entries | 1 | 11,039,343 | 10,946,566 | 1,103.93 | 1,094.66 |
| map | stable | 10,000 | for_each | 10,000 / entries | 1 | 10,308,803 | 10,216,026 | 1,030.88 | 1,021.60 |
| map | stable | 10,000 | from_iter | 10,000 / entries | 1 | 661,067,979 | 660,970,131 | 66,106.80 | 66,097.01 |
| map | stable | 10,000 | get_hit_batch32 | 32 / entries | 1 | 1,644,199 | 1,551,422 | 51,381.22 | 48,481.94 |
| map | stable | 10,000 | get_hit_single | 1 / entries | 1 | 288,527 | 195,750 | 288,527 | 195,750 |
| map | stable | 10,000 | get_key_value_hit | 1 / entries | 1 | 288,610 | 195,837 | 288,610 | 195,837 |
| map | stable | 10,000 | get_key_value_miss | 1 / entries | 1 | 285,677 | 192,904 | 285,677 | 192,904 |
| map | stable | 10,000 | get_miss_single | 1 / entries | 1 | 285,577 | 192,800 | 285,577 | 192,800 |
| map | stable | 10,000 | insert_existing_single | 1 / entries | 1 | 715,020 | 619,087 | 715,020 | 619,087 |
| map | stable | 10,000 | insert_new_single | 1 / entries | 1 | 721,859 | 625,926 | 721,859 | 625,926 |
| map | stable | 10,000 | is_empty | 1 / calls | 1 | 185,596 | 92,947 | 185,596 | 92,947 |
| map | stable | 10,000 | iter_from_seek75_page32 | 32 / entries | 1 | 330,982 | 238,205 | 10,343.19 | 7,443.91 |
| map | stable | 10,000 | iter_full | 10,000 / entries | 1 | 10,429,361 | 10,336,584 | 1,042.94 | 1,033.66 |
| map | stable | 10,000 | iter_prefix32 | 32 / entries | 1 | 327,340 | 234,563 | 10,229.38 | 7,330.09 |
| map | stable | 10,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 389,836 | 297,059 | 12,182.38 | 9,283.09 |
| map | stable | 10,000 | iter_rev_full | 10,000 / entries | 1 | 11,019,800 | 10,927,023 | 1,101.98 | 1,092.70 |
| map | stable | 10,000 | iter_rev_prefix32 | 32 / entries | 1 | 392,718 | 299,941 | 12,272.44 | 9,373.16 |
| map | stable | 10,000 | keys_full | 10,000 / entries | 1 | 7,381,867 | 7,289,090 | 738.19 | 728.91 |
| map | stable | 10,000 | keys_prefix32 | 32 / entries | 1 | 314,327 | 221,550 | 9,822.72 | 6,923.44 |
| map | stable | 10,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 385,357 | 292,584 | 12,042.41 | 9,143.25 |
| map | stable | 10,000 | keys_range_seek75_page32 | 32 / entries | 1 | 319,311 | 226,538 | 9,978.47 | 7,079.31 |
| map | stable | 10,000 | keys_rev_full | 10,000 / entries | 1 | 7,861,696 | 7,768,919 | 786.17 | 776.89 |
| map | stable | 10,000 | keys_rev_prefix32 | 32 / entries | 1 | 379,566 | 286,789 | 11,861.44 | 8,962.16 |
| map | stable | 10,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 319,292 | 226,515 | 9,977.88 | 7,078.59 |
| map | stable | 10,000 | last | 1 / calls | 1 | 372,834 | 280,057 | 372,834 | 280,057 |
| map | stable | 10,000 | len | 1 / calls | 1 | 185,594 | 92,945 | 185,594 | 92,945 |
| map | stable | 10,000 | new | 1 / calls | 1 | 416,670 | 318,861 | 416,670 | 318,861 |
| map | stable | 10,000 | pop_first | 1 / entries | 1 | 479,723 | 383,790 | 479,723 | 383,790 |
| map | stable | 10,000 | pop_last | 1 / entries | 1 | 557,160 | 461,227 | 557,160 | 461,227 |
| map | stable | 10,000 | populate | 10,000 / entry | 20 | 647,452,392 | 645,509,826 | 64,745.24 | 64,550.98 |
| map | stable | 10,000 | put_existing_single | 1 / entries | 1 | 714,325 | 618,392 | 714,325 | 618,392 |
| map | stable | 10,000 | put_new_single | 1 / entries | 1 | 721,164 | 625,231 | 721,164 | 625,231 |
| map | stable | 10,000 | range_rev_seek75_page32 | 32 / entries | 1 | 568,507 | 475,734 | 17,765.84 | 14,866.69 |
| map | stable | 10,000 | range_seek75_page32 | 32 / entries | 1 | 501,594 | 408,817 | 15,674.81 | 12,775.53 |
| map | stable | 10,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 385,494 | 292,721 | 12,046.69 | 9,147.53 |
| map | stable | 10,000 | read_keys_seek75_page32 | 32 / entries | 1 | 318,703 | 225,930 | 9,959.47 | 7,060.31 |
| map | stable | 10,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 567,095 | 474,322 | 17,721.72 | 14,822.56 |
| map | stable | 10,000 | read_page_seek75_page32 | 32 / entries | 1 | 500,262 | 407,489 | 15,633.19 | 12,734.03 |
| map | stable | 10,000 | remove_hit_single | 1 / entries | 1 | 553,954 | 458,021 | 553,954 | 458,021 |
| map | stable | 10,000 | remove_miss_single | 1 / entries | 1 | 303,447 | 207,514 | 303,447 | 207,514 |
| map | stable | 10,000 | replace_hit_single | 1 / entries | 1 | 717,436 | 621,503 | 717,436 | 621,503 |
| map | stable | 10,000 | replace_miss_single | 1 / entries | 1 | 303,138 | 207,205 | 303,138 | 207,205 |
| map | stable | 10,000 | retain_all_bounded1024 | 10,000 / entries | 10 | 869,497,615 | 868,538,285 | 86,949.76 | 86,853.83 |
| map | stable | 10,000 | retain_budget32 | 32 / entries | 1 | 3,098,943 | 3,003,010 | 96,841.97 | 93,844.06 |
| map | stable | 10,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 376,811 | 284,034 | 11,775.34 | 8,876.06 |
| map | stable | 10,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 390,253 | 297,476 | 12,195.41 | 9,296.12 |
| map | stable | 10,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 376,325 | 283,548 | 11,760.16 | 8,860.88 |
| map | stable | 10,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 376,315 | 283,538 | 11,759.84 | 8,860.56 |
| map | stable | 10,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 388,716 | 295,939 | 12,147.38 | 9,248.09 |
| map | stable | 10,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 389,224 | 296,447 | 12,163.25 | 9,263.97 |
| map | stable | 10,000 | storage | 1 / calls | 1 | 184,100 | 91,451 | 184,100 | 91,451 |
| map | stable | 10,000 | swap_existing_single | 1 / entries | 1 | 715,546 | 619,613 | 715,546 | 619,613 |
| map | stable | 10,000 | swap_new_single | 1 / entries | 1 | 721,882 | 625,949 | 721,882 | 625,949 |
| map | stable | 10,000 | take_entry_hit_single | 1 / entries | 1 | 554,487 | 458,554 | 554,487 | 458,554 |
| map | stable | 10,000 | take_entry_miss_single | 1 / entries | 1 | 303,455 | 207,522 | 303,455 | 207,522 |
| map | stable | 10,000 | take_hit_single | 1 / entries | 1 | 554,467 | 458,534 | 554,467 | 458,534 |
| map | stable | 10,000 | take_miss_single | 1 / entries | 1 | 303,455 | 207,522 | 303,455 | 207,522 |
| map | stable | 10,000 | try_extend_new32 | 32 / entries | 1 | 3,013,447 | 2,917,514 | 94,170.22 | 91,172.31 |
| map | stable | 10,000 | try_fold_full | 10,000 / entries | 1 | 20,209,709 | 20,116,932 | 2,020.97 | 2,011.69 |
| map | stable | 10,000 | try_fold_prefix32 | 32 / entries | 1 | 358,984 | 266,207 | 11,218.25 | 8,318.97 |
| map | stable | 10,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 317,438 | 224,661 | 9,919.94 | 7,020.66 |
| map | stable | 10,000 | try_next_seek75_page32 | 32 / entries | 1 | 330,206 | 237,429 | 10,318.94 | 7,419.66 |
| map | stable | 10,000 | upsert_existing_single | 1 / entries | 1 | 717,487 | 621,554 | 717,487 | 621,554 |
| map | stable | 10,000 | upsert_new_single | 1 / entries | 1 | 835,111 | 739,178 | 835,111 | 739,178 |
| map | stable | 10,000 | values_full | 10,000 / entries | 1 | 10,378,927 | 10,286,150 | 1,037.89 | 1,028.62 |
| map | stable | 10,000 | values_prefix32 | 32 / entries | 1 | 326,746 | 233,969 | 10,210.81 | 7,311.53 |
| map | stable | 10,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 330,269 | 237,492 | 10,320.91 | 7,421.62 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 295,668 | 202,891 | 295,668 | 202,891 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,531,146 | 98,438,369 | 985.31 | 984.38 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 295,695 | 202,918 | 295,695 | 202,918 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,431,165 | 99,338,388 | 994.31 | 993.38 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 12,803,749,097 | 12,794,347,663 | 128,037.49 | 127,943.48 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 5,586,544 | 5,490,611 | 174,579.50 | 171,581.59 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 342,558 | 249,781 | 10,704.94 | 7,805.66 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 294,258 | 201,485 | 294,258 | 201,485 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 287,342 | 194,569 | 287,342 | 194,569 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,774,516,198 | 6,774,418,350 | 67,745.16 | 67,744.18 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,930,619,976 | 6,921,218,542 | 69,306.20 | 69,212.19 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 322,540 | 229,763 | 10,079.38 | 7,180.09 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 335,477 | 242,700 | 10,483.66 | 7,584.38 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 732,559 | 636,626 | 732,559 | 636,626 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 300,192 | 204,259 | 300,192 | 204,259 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,769,804 | 8,673,871 | 274,056.38 | 271,058.47 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,727,133 | 2,631,200 | 85,222.91 | 82,225 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,569,493 | 3,473,560 | 111,546.66 | 108,548.75 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,422,108,245 | 3,422,010,397 | 34,221.08 | 34,220.10 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,525,173,882 | 3,515,772,448 | 35,251.74 | 35,157.72 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 295,685 | 202,908 | 295,685 | 202,908 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,331,001 | 99,238,224 | 993.31 | 992.38 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,177,694 | 54,084,917 | 1,083.53 | 1,081.68 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,331,148 | 99,238,371 | 993.31 | 992.38 |
| map | stable | 100,000 | first | 1 / calls | 1 | 296,185 | 203,408 | 296,185 | 203,408 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,530,963 | 107,438,186 | 1,075.31 | 1,074.38 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,230,423 | 100,137,646 | 1,002.30 | 1,001.38 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,774,473,939 | 6,774,376,091 | 67,744.74 | 67,743.76 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,641,419 | 1,548,642 | 51,294.34 | 48,395.06 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 294,570 | 201,793 | 294,570 | 201,793 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 294,653 | 201,880 | 294,653 | 201,880 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 287,257 | 194,484 | 287,257 | 194,484 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 287,157 | 194,380 | 287,157 | 194,380 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 730,868 | 634,935 | 730,868 | 634,935 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 716,422 | 620,489 | 716,422 | 620,489 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 185,596 | 92,947 | 185,596 | 92,947 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 335,700 | 242,923 | 10,490.62 | 7,591.34 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,430,981 | 101,338,204 | 1,014.31 | 1,013.38 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 317,149 | 224,372 | 9,910.91 | 7,011.62 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 411,390 | 318,613 | 12,855.94 | 9,956.66 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 107,160,346 | 107,067,569 | 1,071.60 | 1,070.68 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 426,829 | 334,052 | 13,338.41 | 10,439.12 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,031,055 | 70,938,278 | 710.31 | 709.38 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 305,787 | 213,010 | 9,555.84 | 6,656.56 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 407,770 | 314,997 | 12,742.81 | 9,843.66 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 323,363 | 230,590 | 10,105.09 | 7,205.94 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 75,673,574 | 75,580,797 | 756.74 | 755.81 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 413,592 | 320,815 | 12,924.75 | 10,025.47 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 323,886 | 231,109 | 10,121.44 | 7,222.16 |
| map | stable | 100,000 | last | 1 / calls | 1 | 402,065 | 309,288 | 402,065 | 309,288 |
| map | stable | 100,000 | len | 1 / calls | 1 | 185,594 | 92,945 | 185,594 | 92,945 |
| map | stable | 100,000 | new | 1 / calls | 1 | 416,670 | 318,861 | 416,670 | 318,861 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 475,811 | 379,878 | 475,811 | 379,878 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 560,784 | 464,851 | 560,784 | 464,851 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 8,207,722,353 | 8,188,675,840 | 82,077.22 | 81,886.76 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 730,173 | 634,240 | 730,173 | 634,240 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 715,727 | 619,794 | 715,727 | 619,794 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 670,920 | 578,147 | 20,966.25 | 18,067.09 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 586,188 | 493,411 | 18,318.38 | 15,419.09 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 407,848 | 315,075 | 12,745.25 | 9,846.09 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 323,207 | 230,434 | 10,100.22 | 7,201.06 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 669,449 | 576,676 | 20,920.28 | 18,021.12 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 584,542 | 491,769 | 18,266.94 | 15,367.78 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 569,418 | 473,485 | 569,418 | 473,485 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 300,450 | 204,517 | 300,450 | 204,517 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 732,516 | 636,583 | 732,516 | 636,583 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 300,141 | 204,208 | 300,141 | 204,208 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 9,321,537,136 | 9,312,135,702 | 93,215.37 | 93,121.36 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,630,070 | 2,534,137 | 82,189.69 | 79,191.78 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 398,385 | 305,608 | 12,449.53 | 9,550.25 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 411,162 | 318,385 | 12,848.81 | 9,949.53 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 397,899 | 305,122 | 12,434.34 | 9,535.06 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 397,889 | 305,112 | 12,434.03 | 9,534.75 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 410,270 | 317,493 | 12,820.94 | 9,921.66 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 410,133 | 317,356 | 12,816.66 | 9,917.38 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 184,100 | 91,451 | 184,100 | 91,451 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 731,394 | 635,461 | 731,394 | 635,461 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 716,445 | 620,512 | 716,445 | 620,512 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 570,010 | 474,077 | 570,010 | 474,077 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 300,945 | 205,012 | 300,945 | 205,012 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 569,931 | 473,998 | 569,931 | 473,998 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 300,458 | 204,525 | 300,458 | 204,525 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,576,133 | 3,480,200 | 111,754.16 | 108,756.25 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,231,329 | 199,138,552 | 1,992.31 | 1,991.39 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 348,793 | 256,016 | 10,899.78 | 8,000.50 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 322,032 | 229,255 | 10,063.50 | 7,164.22 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 335,154 | 242,377 | 10,473.56 | 7,574.28 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 732,567 | 636,634 | 732,567 | 636,634 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 826,677 | 730,744 | 826,677 | 730,744 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,930,547 | 100,837,770 | 1,009.31 | 1,008.38 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 316,555 | 223,778 | 9,892.34 | 6,993.06 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 334,987 | 242,210 | 10,468.34 | 7,569.06 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 331,414 | 239,095 | 10,356.69 | 7,471.72 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 116,159 | 23,840 | 116,159 | 23,840 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 110,701 | 18,382 | 110,701 | 18,382 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,435,944 | 1,340,396 | 44,873.25 | 41,887.38 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 223,223 | 127,675 | 223,223 | 127,675 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 346,699 | 254,380 | 10,834.34 | 7,949.38 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 116,264 | 23,945 | 116,264 | 23,945 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 111,190 | 18,871 | 111,190 | 18,871 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 250,033 | 157,714 | 2,500.33 | 1,577.14 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 248,627 | 156,308 | 2,486.27 | 1,563.08 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,823,642 | 1,727,735 | 56,988.81 | 53,991.72 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 233,503 | 137,716 | 233,503 | 137,716 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 104,453 | 12,134 | 104,453 | 12,134 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 122,270 | 29,951 | 122,270 | 29,951 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 154,339 | 62,020 | 4,823.09 | 1,938.12 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 197,796 | 105,477 | 1,977.96 | 1,054.77 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 250,094 | 157,775 | 2,500.94 | 1,577.75 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 196,434 | 104,115 | 1,964.34 | 1,041.15 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 248,601 | 156,282 | 2,486.01 | 1,562.82 |
| node-store | retained | 100 | len | 1 / call | 1 | 104,462 | 12,143 | 104,462 | 12,143 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,114,601 | 5,019,036 | 51,146.01 | 50,190.36 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,660,547 | 2,564,999 | 83,142.09 | 80,156.22 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 137,332 | 41,763 | 137,332 | 41,763 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 360,591 | 265,167 | 360,591 | 265,167 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 121,322 | 29,003 | 121,322 | 29,003 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 270,421 | 177,837 | 270,421 | 177,837 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 243,061 | 150,731 | 243,061 | 150,731 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 229,065 | 136,746 | 2,290.65 | 1,367.46 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 270,091 | 177,772 | 2,700.91 | 1,777.72 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 234,509 | 142,179 | 234,509 | 142,179 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 99,836 | 7,517 | 99,836 | 7,517 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,719,747 | 1,627,184 | 53,742.09 | 50,849.50 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 359,505 | 267,186 | 359,505 | 267,186 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 274,673 | 182,094 | 274,673 | 182,094 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 4,244,772 | 4,148,973 | 132,649.12 | 129,655.41 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 629,338 | 533,546 | 629,338 | 533,546 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,735,032 | 1,642,469 | 54,219.75 | 51,327.16 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 359,601 | 267,282 | 359,601 | 267,282 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 355,162 | 262,583 | 355,162 | 262,583 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,208,194 | 15,115,615 | 1,520.82 | 1,511.56 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,108,031 | 15,015,452 | 1,510.80 | 1,501.55 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 2,691,067 | 2,595,146 | 84,095.84 | 81,098.31 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 994,036 | 897,867 | 994,036 | 897,867 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 105,197 | 12,618 | 105,197 | 12,618 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 369,911 | 277,332 | 369,911 | 277,332 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 391,643 | 299,064 | 12,238.84 | 9,345.75 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,960,796 | 9,868,217 | 996.08 | 986.82 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,208,255 | 15,115,676 | 1,520.83 | 1,511.57 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,860,892 | 9,768,313 | 986.09 | 976.83 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,108,005 | 15,015,426 | 1,510.80 | 1,501.54 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 105,206 | 12,627 | 105,206 | 12,627 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 599,862,397 | 597,952,211 | 59,986.24 | 59,795.22 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 15,157,880 | 15,062,088 | 473,683.75 | 470,690.25 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 379,170 | 283,611 | 379,170 | 283,611 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,421,753 | 1,325,961 | 1,421,753 | 1,325,961 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 368,965 | 276,386 | 368,965 | 276,386 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 575,271 | 482,822 | 575,271 | 482,822 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 490,676 | 398,097 | 490,676 | 398,097 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,691,029 | 13,598,450 | 1,369.10 | 1,359.85 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,760,320 | 17,667,741 | 1,776.03 | 1,766.77 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 323,579 | 231,000 | 323,579 | 231,000 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 100,580 | 8,001 | 100,580 | 8,001 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,524,282 | 4,431,967 | 141,383.81 | 138,498.97 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 277,125 | 184,800 | 277,125 | 184,800 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 351,953 | 259,394 | 351,953 | 259,394 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,325,785 | 12,230,016 | 385,180.78 | 382,188 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 706,924 | 611,132 | 706,924 | 611,132 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,539,567 | 6,447,252 | 204,361.47 | 201,476.62 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 277,239 | 184,914 | 277,239 | 184,914 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 432,562 | 340,003 | 432,562 | 340,003 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,777,766 | 149,685,207 | 1,497.78 | 1,496.85 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,777,373 | 148,684,814 | 1,487.77 | 1,486.85 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,642,865 | 2,546,843 | 82,589.53 | 79,588.84 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 938,724 | 842,575 | 938,724 | 842,575 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 105,168 | 12,609 | 105,168 | 12,609 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 289,928 | 197,369 | 289,928 | 197,369 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 471,053 | 378,494 | 14,720.41 | 11,827.94 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,297,698 | 97,205,139 | 972.98 | 972.05 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,777,827 | 149,685,268 | 1,497.78 | 1,496.85 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,297,113 | 96,204,554 | 962.97 | 962.05 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,777,347 | 148,684,788 | 1,487.77 | 1,486.85 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 105,177 | 12,618 | 105,177 | 12,618 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 6,158,645,963 | 6,139,919,426 | 61,586.46 | 61,399.19 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 36,500,076 | 36,404,307 | 1,140,627.38 | 1,137,634.59 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 299,780 | 204,001 | 299,780 | 204,001 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 2,150,264 | 2,054,472 | 2,150,264 | 2,054,472 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 289,080 | 196,521 | 289,080 | 196,521 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 509,833 | 417,632 | 509,833 | 417,632 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 567,148 | 474,817 | 567,148 | 474,817 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 132,730,352 | 132,637,793 | 1,327.30 | 1,326.38 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 174,333,589 | 174,241,030 | 1,743.34 | 1,742.41 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 334,658 | 242,202 | 334,658 | 242,202 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 100,551 | 7,992 | 100,551 | 7,992 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 642,167 | 549,390 | 20,067.72 | 17,168.44 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 206,102 | 113,329 | 206,102 | 113,329 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 200,728 | 107,951 | 200,728 | 107,951 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,076,019 | 1,980,013 | 64,875.59 | 61,875.41 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 400,535 | 304,529 | 400,535 | 304,529 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 681,860 | 589,083 | 21,308.12 | 18,408.84 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 206,207 | 113,434 | 206,207 | 113,434 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 201,002 | 108,225 | 201,002 | 108,225 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 344,361 | 251,584 | 3,443.61 | 2,515.84 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 342,977 | 250,200 | 3,429.77 | 2,502 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,207,121 | 2,110,859 | 68,972.53 | 65,964.34 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 402,729 | 306,356 | 402,729 | 306,356 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 185,908 | 93,145 | 185,908 | 93,145 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 212,081 | 119,304 | 212,081 | 119,304 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 245,218 | 152,441 | 7,663.06 | 4,763.78 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 292,433 | 199,656 | 2,924.33 | 1,996.56 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 344,422 | 251,645 | 3,444.22 | 2,516.45 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 291,087 | 198,310 | 2,910.87 | 1,983.10 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 342,951 | 250,174 | 3,429.51 | 2,501.74 |
| node-store | stable | 100 | len | 1 / call | 1 | 185,917 | 93,154 | 185,917 | 93,154 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,491,355 | 5,395,355 | 54,913.55 | 53,953.55 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,142,553 | 3,046,547 | 98,204.78 | 95,204.59 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 227,025 | 131,009 | 227,025 | 131,009 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 531,390 | 435,384 | 531,390 | 435,384 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 210,916 | 118,139 | 210,916 | 118,139 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 350,438 | 257,535 | 350,438 | 257,535 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 360,468 | 267,426 | 360,468 | 267,426 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 338,150 | 245,373 | 3,381.50 | 2,453.73 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 400,616 | 307,839 | 4,006.16 | 3,078.39 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 340,919 | 247,877 | 340,919 | 247,877 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 181,180 | 88,417 | 181,180 | 88,417 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,421,944 | 1,329,031 | 44,435.75 | 41,532.22 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 293,509 | 200,730 | 293,509 | 200,730 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 288,087 | 195,064 | 288,087 | 195,064 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 5,111,232 | 5,014,957 | 159,726 | 156,717.41 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 733,761 | 637,610 | 733,761 | 637,610 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,461,637 | 1,368,724 | 45,676.16 | 42,772.62 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 293,614 | 200,835 | 293,614 | 200,835 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 288,689 | 195,666 | 288,689 | 195,666 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,790,377 | 15,697,341 | 1,579.04 | 1,569.73 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,689,988 | 15,596,952 | 1,569.00 | 1,559.70 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 3,254,006 | 3,157,745 | 101,687.69 | 98,679.53 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 1,167,103 | 1,070,589 | 1,167,103 | 1,070,589 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 186,312 | 93,394 | 186,312 | 93,394 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 303,334 | 210,311 | 303,334 | 210,311 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 486,590 | 393,567 | 15,205.94 | 12,298.97 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,488,507 | 10,395,471 | 1,048.85 | 1,039.55 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,790,438 | 15,697,402 | 1,579.04 | 1,569.74 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,388,160 | 10,295,124 | 1,038.82 | 1,029.51 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,689,962 | 15,596,926 | 1,569.00 | 1,559.69 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 186,321 | 93,403 | 186,321 | 93,403 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 701,339,811 | 699,421,154 | 70,133.98 | 69,942.12 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 16,058,788 | 15,962,513 | 501,837.12 | 498,828.53 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 313,916 | 217,650 | 313,916 | 217,650 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,537,855 | 1,441,704 | 1,537,855 | 1,441,704 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 302,497 | 209,474 | 302,497 | 209,474 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 601,489 | 508,948 | 601,489 | 508,948 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 604,052 | 511,263 | 604,052 | 511,263 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 16,138,202 | 16,045,166 | 1,613.82 | 1,604.52 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 23,168,388 | 23,075,352 | 2,316.84 | 2,307.54 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 429,334 | 336,545 | 429,334 | 336,545 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 181,695 | 88,777 | 181,695 | 88,777 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 868,015 | 774,992 | 27,125.47 | 24,218.50 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 291,352 | 198,335 | 291,352 | 198,335 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 285,852 | 192,816 | 285,852 | 192,816 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,128,773 | 13,032,508 | 410,274.16 | 407,265.88 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 811,855 | 715,603 | 811,855 | 715,603 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 907,708 | 814,685 | 28,365.88 | 25,458.91 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 291,457 | 198,440 | 291,457 | 198,440 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 286,459 | 193,423 | 286,459 | 193,423 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,769,973 | 154,676,937 | 1,547.70 | 1,546.77 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,769,917 | 153,676,881 | 1,537.70 | 1,536.77 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,213,657 | 3,117,263 | 100,426.78 | 97,414.47 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 1,127,991 | 1,031,359 | 1,127,991 | 1,031,359 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 186,423 | 93,505 | 186,423 | 93,505 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 303,827 | 210,791 | 303,827 | 210,791 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 486,256 | 393,220 | 15,195.50 | 12,288.12 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,739,534 | 101,646,498 | 1,017.40 | 1,016.46 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,770,034 | 154,676,998 | 1,547.70 | 1,546.77 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,739,510 | 100,646,474 | 1,007.40 | 1,006.46 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,769,891 | 153,676,855 | 1,537.70 | 1,536.77 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 186,432 | 93,514 | 186,432 | 93,514 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 7,226,693,779 | 7,207,889,986 | 72,266.94 | 72,078.90 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 35,469,217 | 35,372,980 | 1,108,413.03 | 1,105,405.62 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 314,017 | 217,771 | 314,017 | 217,771 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 2,274,506 | 2,178,241 | 2,274,506 | 2,178,241 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 302,864 | 209,828 | 302,864 | 209,828 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 609,284 | 516,495 | 609,284 | 516,495 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 592,829 | 499,916 | 592,829 | 499,916 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,258,717 | 158,165,681 | 1,582.59 | 1,581.66 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 229,110,649 | 229,017,613 | 2,291.11 | 2,290.18 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 433,155 | 340,108 | 433,155 | 340,108 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 181,695 | 88,777 | 181,695 | 88,777 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,893,564 | 1,797,036 | 59,173.88 | 56,157.38 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 332,136 | 236,528 | 332,136 | 236,528 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 218,443 | 122,835 | 218,443 | 122,835 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 104,379 | 12,060 | 104,379 | 12,060 |
| rtree | retained | 100 | len | 1 / call | 1 | 104,385 | 12,066 | 104,385 | 12,066 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,786,735 | 3,690,547 | 37,867.35 | 36,905.47 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,552,139 | 1,455,622 | 48,504.34 | 45,488.19 |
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
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,898,737 | 3,802,334 | 121,835.53 | 118,822.94 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,060,455 | 964,847 | 1,060,455 | 964,847 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,055,455 | 959,847 | 1,055,455 | 959,847 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 104,499 | 12,180 | 104,499 | 12,180 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 104,505 | 12,186 | 104,505 | 12,186 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 934,485,780 | 932,440,409 | 93,448.58 | 93,244.04 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 8,133,567 | 8,031,519 | 254,173.97 | 250,984.97 |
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
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 959,150 | 865,999 | 959,150 | 865,999 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 189,897 | 97,582 | 189,897 | 97,582 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 983,118 | 889,702 | 983,118 | 889,702 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 4,464,230 | 4,367,931 | 139,507.19 | 136,497.84 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,614,335 | 1,518,727 | 1,614,335 | 1,518,727 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,236,252 | 1,140,644 | 1,236,252 | 1,140,644 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 104,499 | 12,180 | 104,499 | 12,180 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 104,505 | 12,186 | 104,505 | 12,186 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 14,832,896,198 | 14,812,853,356 | 148,328.96 | 148,128.53 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 27,447,579 | 27,345,180 | 857,736.84 | 854,536.88 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,921,900 | 2,825,180 | 2,921,900 | 2,825,180 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,921,900 | 2,825,180 | 2,921,900 | 2,825,180 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 190,881 | 95,273 | 190,881 | 95,273 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 190,856 | 95,248 | 190,856 | 95,248 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,920,960 | 2,824,385 | 2,920,960 | 2,824,385 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 868,386 | 775,121 | 868,386 | 775,121 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 191,524 | 99,209 | 191,524 | 99,209 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 525,370,674 | 525,271,683 | 5,253.71 | 5,252.72 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 458,003,426 | 457,904,011 | 4,580.03 | 4,579.04 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 458,964,697 | 458,865,681 | 4,589.65 | 4,588.66 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 961,431,596 | 961,332,605 | 9,614.32 | 9,613.33 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 437,007,821 | 436,908,211 | 4,370.08 | 4,369.08 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,347,712 | 2,254,217 | 2,347,712 | 2,254,217 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 190,035 | 97,720 | 190,035 | 97,720 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 1,085,720 | 992,583 | 1,085,720 | 992,583 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,911,894 | 1,814,933 | 59,746.69 | 56,716.66 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 493,780 | 397,728 | 493,780 | 397,728 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 381,865 | 285,813 | 381,865 | 285,813 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 185,434 | 92,785 | 185,434 | 92,785 |
| rtree | stable | 100 | len | 1 / call | 1 | 185,440 | 92,791 | 185,440 | 92,791 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 4,013,380 | 3,916,754 | 40,133.80 | 39,167.54 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,762,142 | 1,665,181 | 55,066.94 | 52,036.91 |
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
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 4,137,944 | 4,041,177 | 129,310.75 | 126,286.78 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,144,563 | 1,048,511 | 1,144,563 | 1,048,511 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,139,831 | 1,043,779 | 1,139,831 | 1,043,779 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 185,554 | 92,905 | 185,554 | 92,905 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 185,560 | 92,911 | 185,560 | 92,911 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 946,809,666 | 944,755,893 | 94,680.97 | 94,475.59 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 8,262,218 | 8,159,592 | 258,194.31 | 254,987.25 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 1,058,321 | 962,264 | 1,058,321 | 962,264 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 1,058,321 | 962,264 | 1,058,321 | 962,264 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 273,917 | 177,865 | 273,917 | 177,865 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 273,696 | 177,639 | 273,696 | 177,639 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 1,058,318 | 962,266 | 1,058,318 | 962,266 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 876,308 | 782,947 | 876,308 | 782,947 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 274,583 | 181,810 | 274,583 | 181,810 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 55,432,332 | 55,332,815 | 5,543.23 | 5,533.28 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 48,896,264 | 48,797,148 | 4,889.63 | 4,879.71 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 48,991,726 | 48,891,695 | 4,899.17 | 4,889.17 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 105,907,634 | 105,808,117 | 10,590.76 | 10,580.81 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 46,634,382 | 46,533,822 | 4,663.44 | 4,653.38 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 1,051,748 | 958,387 | 1,051,748 | 958,387 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 273,061 | 180,288 | 273,061 | 180,288 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 997,146 | 903,283 | 997,146 | 903,283 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 4,690,134 | 4,593,367 | 146,566.69 | 143,542.72 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,776,013 | 1,679,961 | 1,776,013 | 1,679,961 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,320,433 | 1,224,381 | 1,320,433 | 1,224,381 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 185,554 | 92,905 | 185,554 | 92,905 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 185,560 | 92,911 | 185,560 | 92,911 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 14,935,059,947 | 14,914,911,918 | 149,350.60 | 149,149.12 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 26,925,201 | 26,822,287 | 841,412.53 | 838,196.47 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 3,336,244 | 3,238,967 | 3,336,244 | 3,238,967 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 3,336,244 | 3,238,967 | 3,336,244 | 3,238,967 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 274,086 | 178,034 | 274,086 | 178,034 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 274,086 | 178,029 | 274,086 | 178,029 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 3,335,964 | 3,238,826 | 3,335,964 | 3,238,826 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 959,120 | 865,655 | 959,120 | 865,655 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 274,697 | 181,924 | 274,697 | 181,924 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 538,868,277 | 538,769,095 | 5,388.68 | 5,387.69 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 472,794,261 | 472,694,636 | 4,727.94 | 4,726.95 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 472,462,298 | 472,363,093 | 4,724.62 | 4,723.63 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 1,016,452,352 | 1,016,353,170 | 10,164.52 | 10,163.53 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 450,668,918 | 450,569,098 | 4,506.69 | 4,505.69 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 2,531,866 | 2,438,161 | 2,531,866 | 2,438,161 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 273,199 | 180,426 | 273,199 | 180,426 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 1,260,104 | 1,166,509 | 1,260,104 | 1,166,509 |
| set | retained | 100 | all-false-first | 1 / keys | 1 | 119,600 | 27,281 | 119,600 | 27,281 |
| set | retained | 100 | all-true-full | 100 / keys | 1 | 172,005 | 79,686 | 1,720.05 | 796.86 |
| set | retained | 100 | any-first | 1 / keys | 1 | 119,582 | 27,263 | 119,582 | 27,263 |
| set | retained | 100 | any-miss | 100 / keys | 1 | 171,985 | 79,666 | 1,719.85 | 796.66 |
| set | retained | 100 | clear-full-bounded | 100 / keys | 1 | 5,686,129 | 5,590,643 | 56,861.29 | 55,906.43 |
| set | retained | 100 | clear-prefix-32 | 32 / keys | 1 | 2,463,675 | 2,368,189 | 76,989.84 | 74,005.91 |
| set | retained | 100 | clear-zero | 1 / call | 1 | 102,686 | 7,200 | 102,686 | 7,200 |
| set | retained | 100 | contains-hit-32 | 32 / keys | 1 | 309,403 | 217,084 | 9,668.84 | 6,783.88 |
| set | retained | 100 | contains-miss-32 | 32 / keys | 1 | 397,639 | 305,320 | 12,426.22 | 9,541.25 |
| set | retained | 100 | copied-full | 100 / keys | 1 | 5,110,310 | 5,012,952 | 51,103.10 | 50,129.52 |
| set | retained | 100 | copy-into-full-bounded | 100 / keys | 1 | 4,939,702 | 4,844,227 | 49,397.02 | 48,442.27 |
| set | retained | 100 | difference-half-overlap | 100 / keys | 1 | 2,702,110 | 2,604,638 | 27,021.10 | 26,046.38 |
| set | retained | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 3,060,404 | 2,964,918 | 30,604.04 | 29,649.18 |
| set | retained | 100 | extend-existing-32 | 32 / keys | 1 | 1,395,388 | 1,300,047 | 43,605.88 | 40,626.47 |
| set | retained | 100 | extend-new-32 | 32 / keys | 1 | 1,876,011 | 1,780,670 | 58,625.34 | 55,645.94 |
| set | retained | 100 | find-first | 1 / keys | 1 | 119,548 | 27,229 | 119,548 | 27,229 |
| set | retained | 100 | find-last | 100 / keys | 1 | 171,666 | 79,347 | 1,716.66 | 793.47 |
| set | retained | 100 | find-miss | 100 / keys | 1 | 171,754 | 79,435 | 1,717.54 | 794.35 |
| set | retained | 100 | first | 1 / call | 1 | 119,949 | 27,630 | 119,949 | 27,630 |
| set | retained | 100 | fold-full | 100 / keys | 1 | 170,989 | 78,670 | 1,709.89 | 786.70 |
| set | retained | 100 | for-each-full | 100 / keys | 1 | 171,680 | 79,361 | 1,716.80 | 793.61 |
| set | retained | 100 | from-iter-full | 100 / keys | 1 | 4,927,557 | 4,830,172 | 49,275.57 | 48,301.72 |
| set | retained | 100 | get-hit-32 | 32 / keys | 1 | 308,770 | 216,451 | 9,649.06 | 6,764.09 |
| set | retained | 100 | get-miss-32 | 32 / keys | 1 | 396,590 | 304,271 | 12,393.44 | 9,508.47 |
| set | retained | 100 | insert-existing-32 | 32 / keys | 1 | 1,377,430 | 1,281,975 | 43,044.69 | 40,061.72 |
| set | retained | 100 | insert-new-32 | 32 / keys | 1 | 1,859,152 | 1,763,697 | 58,098.50 | 55,115.53 |
| set | retained | 100 | insert-new-one | 1 / keys | 1 | 224,312 | 128,826 | 224,312 | 128,826 |
| set | retained | 100 | intersection-half-overlap | 100 / keys | 1 | 2,713,424 | 2,615,952 | 27,134.24 | 26,159.52 |
| set | retained | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 3,009,444 | 2,913,958 | 30,094.44 | 29,139.58 |
| set | retained | 100 | is-empty | 1 / call | 1 | 104,401 | 12,082 | 104,401 | 12,082 |
| set | retained | 100 | iter-from-75pct-32 | 25 / keys | 1 | 130,362 | 38,043 | 5,214.48 | 1,521.72 |
| set | retained | 100 | iter-full | 100 / keys | 1 | 172,866 | 80,547 | 1,728.66 | 805.47 |
| set | retained | 100 | iter-prefix-32 | 32 / keys | 1 | 133,490 | 41,171 | 4,171.56 | 1,286.59 |
| set | retained | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 140,916 | 48,597 | 4,403.62 | 1,518.66 |
| set | retained | 100 | iter-reverse-full | 100 / keys | 1 | 180,113 | 87,794 | 1,801.13 | 877.94 |
| set | retained | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 136,514 | 44,195 | 4,266.06 | 1,381.09 |
| set | retained | 100 | last | 1 / call | 1 | 124,157 | 31,838 | 124,157 | 31,838 |
| set | retained | 100 | len | 1 / call | 1 | 104,410 | 12,091 | 104,410 | 12,091 |
| set | retained | 100 | new-empty | 1 / call | 1 | 271,028 | 173,657 | 271,028 | 173,657 |
| set | retained | 100 | pop-first-32 | 32 / keys | 1 | 2,427,767 | 2,332,281 | 75,867.72 | 72,883.78 |
| set | retained | 100 | pop-last-32 | 32 / keys | 1 | 2,408,619 | 2,313,133 | 75,269.34 | 72,285.41 |
| set | retained | 100 | populate | 100 / entry | 1 | 4,618,015 | 4,522,725 | 46,180.15 | 45,227.25 |
| set | retained | 100 | range-empty | 1 / call | 1 | 119,597 | 27,278 | 119,597 | 27,278 |
| set | retained | 100 | range-middle-32 | 32 / keys | 1 | 145,376 | 53,057 | 4,543 | 1,658.03 |
| set | retained | 100 | range-reverse-middle-32 | 32 / keys | 1 | 151,467 | 59,148 | 4,733.34 | 1,848.38 |
| set | retained | 100 | read-page-middle-32 | 32 / keys | 1 | 144,951 | 52,632 | 4,529.72 | 1,644.75 |
| set | retained | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 151,701 | 59,382 | 4,740.66 | 1,855.69 |
| set | retained | 100 | read-page-zero | 1 / call | 1 | 99,654 | 7,335 | 99,654 | 7,335 |
| set | retained | 100 | remove-miss-32 | 32 / keys | 1 | 716,545 | 621,090 | 22,392.03 | 19,409.06 |
| set | retained | 100 | remove-present-32 | 32 / keys | 1 | 2,430,224 | 2,334,769 | 75,944.50 | 72,961.53 |
| set | retained | 100 | retain-even-full-bounded | 100 / keys | 1 | 3,623,082 | 3,527,596 | 36,230.82 | 35,275.96 |
| set | retained | 100 | take-miss-32 | 32 / keys | 1 | 716,723 | 621,268 | 22,397.59 | 19,414.62 |
| set | retained | 100 | take-present-32 | 32 / keys | 1 | 2,433,026 | 2,337,571 | 76,032.06 | 73,049.09 |
| set | retained | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,395,224 | 1,299,883 | 43,600.75 | 40,621.34 |
| set | retained | 100 | try-extend-new-32 | 32 / keys | 1 | 1,876,298 | 1,780,957 | 58,634.31 | 55,654.91 |
| set | retained | 100 | try-fold-full | 100 / keys | 1 | 248,942 | 156,623 | 2,489.42 | 1,566.23 |
| set | retained | 100 | try-next-prefix-32 | 32 / keys | 1 | 132,687 | 40,368 | 4,146.47 | 1,261.50 |
| set | retained | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 135,122 | 42,803 | 4,222.56 | 1,337.59 |
| set | retained | 100 | union-half-overlap | 100 / keys | 1 | 7,635,824 | 7,538,352 | 76,358.24 | 75,383.52 |
| set | retained | 100 | union-half-overlap-bounded | 200 / keys | 2 | 9,512,173 | 9,321,201 | 47,560.86 | 46,606.00 |
| set | retained | 10,000 | all-false-first | 1 / keys | 1 | 200,621 | 108,302 | 200,621 | 108,302 |
| set | retained | 10,000 | all-true-full | 10,000 / keys | 1 | 6,701,845 | 6,609,526 | 670.18 | 660.95 |
| set | retained | 10,000 | any-first | 1 / keys | 1 | 200,603 | 108,284 | 200,603 | 108,284 |
| set | retained | 10,000 | any-miss | 10,000 / keys | 1 | 6,701,825 | 6,609,506 | 670.18 | 660.95 |
| set | retained | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 992,374,862 | 991,420,013 | 99,237.49 | 99,142.00 |
| set | retained | 10,000 | clear-prefix-32 | 32 / keys | 1 | 3,378,673 | 3,283,187 | 105,583.53 | 102,599.59 |
| set | retained | 10,000 | clear-zero | 1 / call | 1 | 102,806 | 7,320 | 102,806 | 7,320 |
| set | retained | 10,000 | contains-hit-32 | 32 / keys | 1 | 508,192 | 415,991 | 15,881 | 12,999.72 |
| set | retained | 10,000 | contains-miss-32 | 32 / keys | 1 | 785,586 | 693,385 | 24,549.56 | 21,668.28 |
| set | retained | 10,000 | copied-full | 10,000 / keys | 1 | 572,605,463 | 572,508,078 | 57,260.55 | 57,250.81 |
| set | retained | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 577,472,962 | 576,518,113 | 57,747.30 | 57,651.81 |
| set | retained | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 289,036,004 | 288,938,532 | 28,903.60 | 28,893.85 |
| set | retained | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 355,852,173 | 354,897,313 | 35,585.22 | 35,489.73 |
| set | retained | 10,000 | extend-existing-32 | 32 / keys | 1 | 1,711,969 | 1,616,483 | 53,499.03 | 50,515.09 |
| set | retained | 10,000 | extend-new-32 | 32 / keys | 1 | 2,451,951 | 2,356,465 | 76,623.47 | 73,639.53 |
| set | retained | 10,000 | find-first | 1 / keys | 1 | 200,569 | 108,250 | 200,569 | 108,250 |
| set | retained | 10,000 | find-last | 10,000 / keys | 1 | 6,681,706 | 6,589,387 | 668.17 | 658.94 |
| set | retained | 10,000 | find-miss | 10,000 / keys | 1 | 6,681,794 | 6,589,475 | 668.18 | 658.95 |
| set | retained | 10,000 | first | 1 / call | 1 | 200,970 | 108,651 | 200,970 | 108,651 |
| set | retained | 10,000 | fold-full | 10,000 / keys | 1 | 6,671,009 | 6,578,690 | 667.10 | 657.87 |
| set | retained | 10,000 | for-each-full | 10,000 / keys | 1 | 6,731,100 | 6,638,781 | 673.11 | 663.88 |
| set | retained | 10,000 | from-iter-full | 10,000 / keys | 1 | 562,811,871 | 562,714,486 | 56,281.19 | 56,271.45 |
| set | retained | 10,000 | get-hit-32 | 32 / keys | 1 | 507,815 | 415,614 | 15,869.22 | 12,987.94 |
| set | retained | 10,000 | get-miss-32 | 32 / keys | 1 | 784,793 | 692,592 | 24,524.78 | 21,643.50 |
| set | retained | 10,000 | insert-existing-32 | 32 / keys | 1 | 1,715,548 | 1,620,207 | 53,610.88 | 50,631.47 |
| set | retained | 10,000 | insert-new-32 | 32 / keys | 1 | 2,443,190 | 2,347,849 | 76,349.69 | 73,370.28 |
| set | retained | 10,000 | insert-new-one | 1 / keys | 1 | 557,783 | 462,297 | 557,783 | 462,297 |
| set | retained | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 288,951,637 | 288,854,165 | 28,895.16 | 28,885.42 |
| set | retained | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 358,560,928 | 357,606,068 | 35,856.09 | 35,760.61 |
| set | retained | 10,000 | is-empty | 1 / call | 1 | 104,521 | 12,202 | 104,521 | 12,202 |
| set | retained | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 465,927 | 373,608 | 14,560.22 | 11,675.25 |
| set | retained | 10,000 | iter-full | 10,000 / keys | 1 | 6,791,686 | 6,699,367 | 679.17 | 669.94 |
| set | retained | 10,000 | iter-prefix-32 | 32 / keys | 1 | 294,810 | 202,491 | 9,212.81 | 6,327.84 |
| set | retained | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 522,869 | 430,550 | 16,339.66 | 13,454.69 |
| set | retained | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,276,627 | 7,184,308 | 727.66 | 718.43 |
| set | retained | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 512,843 | 420,524 | 16,026.34 | 13,141.38 |
| set | retained | 10,000 | last | 1 / call | 1 | 417,254 | 324,935 | 417,254 | 324,935 |
| set | retained | 10,000 | len | 1 / call | 1 | 104,530 | 12,211 | 104,530 | 12,211 |
| set | retained | 10,000 | new-empty | 1 / call | 1 | 271,028 | 173,657 | 271,028 | 173,657 |
| set | retained | 10,000 | pop-first-32 | 32 / keys | 1 | 3,381,741 | 3,286,255 | 105,679.41 | 102,695.47 |
| set | retained | 10,000 | pop-last-32 | 32 / keys | 1 | 3,343,974 | 3,248,488 | 104,499.19 | 101,515.25 |
| set | retained | 10,000 | populate | 10,000 / entry | 20 | 537,538,998 | 535,630,680 | 53,753.90 | 53,563.07 |
| set | retained | 10,000 | range-empty | 1 / call | 1 | 365,517 | 273,198 | 365,517 | 273,198 |
| set | retained | 10,000 | range-middle-32 | 32 / keys | 1 | 465,642 | 373,323 | 14,551.31 | 11,666.34 |
| set | retained | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 519,685 | 427,383 | 16,240.16 | 13,355.72 |
| set | retained | 10,000 | read-page-middle-32 | 32 / keys | 1 | 464,797 | 372,510 | 14,524.91 | 11,640.94 |
| set | retained | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 519,184 | 426,897 | 16,224.50 | 13,340.53 |
| set | retained | 10,000 | read-page-zero | 1 / call | 1 | 99,654 | 7,335 | 99,654 | 7,335 |
| set | retained | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,250,910 | 1,155,569 | 39,090.94 | 36,111.53 |
| set | retained | 10,000 | remove-present-32 | 32 / keys | 1 | 3,376,454 | 3,281,113 | 105,514.19 | 102,534.78 |
| set | retained | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 717,700,557 | 716,745,708 | 71,770.06 | 71,674.57 |
| set | retained | 10,000 | take-miss-32 | 32 / keys | 1 | 1,251,120 | 1,155,779 | 39,097.50 | 36,118.09 |
| set | retained | 10,000 | take-present-32 | 32 / keys | 1 | 3,379,288 | 3,283,947 | 105,602.75 | 102,623.34 |
| set | retained | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 1,752,020 | 1,656,534 | 54,750.62 | 51,766.69 |
| set | retained | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,468,254 | 2,372,768 | 77,132.94 | 74,149 |
| set | retained | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,421,462 | 14,329,143 | 1,442.15 | 1,432.91 |
| set | retained | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 294,007 | 201,688 | 9,187.72 | 6,302.75 |
| set | retained | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 511,672 | 419,353 | 15,989.75 | 13,104.78 |
| set | retained | 10,000 | union-half-overlap | 10,000 / keys | 1 | 868,025,653 | 867,928,181 | 86,802.57 | 86,792.82 |
| set | retained | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,059,815,627 | 1,057,905,907 | 52,990.78 | 52,895.30 |
| set | retained | 100,000 | all-false-first | 1 / keys | 1 | 203,818 | 111,499 | 203,818 | 111,499 |
| set | retained | 100,000 | all-true-full | 100,000 / keys | 1 | 65,585,429 | 65,493,110 | 655.85 | 654.93 |
| set | retained | 100,000 | any-first | 1 / keys | 1 | 203,800 | 111,481 | 203,800 | 111,481 |
| set | retained | 100,000 | any-miss | 100,000 / keys | 1 | 65,585,409 | 65,493,090 | 655.85 | 654.93 |
| set | retained | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 10,903,738,685 | 10,894,381,068 | 109,037.39 | 108,943.81 |
| set | retained | 100,000 | clear-prefix-32 | 32 / keys | 1 | 3,688,649 | 3,593,163 | 115,270.28 | 112,286.34 |
| set | retained | 100,000 | clear-zero | 1 / call | 1 | 102,806 | 7,320 | 102,806 | 7,320 |
| set | retained | 100,000 | contains-hit-32 | 32 / keys | 1 | 553,134 | 460,933 | 17,285.44 | 14,404.16 |
| set | retained | 100,000 | contains-miss-32 | 32 / keys | 1 | 779,154 | 686,953 | 24,348.56 | 21,467.28 |
| set | retained | 100,000 | copied-full | 100,000 / keys | 1 | 5,896,797,692 | 5,896,700,324 | 58,967.98 | 58,967.00 |
| set | retained | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,093,223,124 | 6,083,865,507 | 60,932.23 | 60,838.66 |
| set | retained | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 2,970,930,805 | 2,970,833,333 | 29,709.31 | 29,708.33 |
| set | retained | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 3,876,598,652 | 3,867,241,024 | 38,765.99 | 38,672.41 |
| set | retained | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,111,264 | 2,015,778 | 65,977 | 62,993.06 |
| set | retained | 100,000 | extend-new-32 | 32 / keys | 1 | 2,698,702 | 2,603,216 | 84,334.44 | 81,350.50 |
| set | retained | 100,000 | find-first | 1 / keys | 1 | 203,766 | 111,447 | 203,766 | 111,447 |
| set | retained | 100,000 | find-last | 100,000 / keys | 1 | 65,385,290 | 65,292,971 | 653.85 | 652.93 |
| set | retained | 100,000 | find-miss | 100,000 / keys | 1 | 65,385,378 | 65,293,059 | 653.85 | 652.93 |
| set | retained | 100,000 | first | 1 / call | 1 | 204,167 | 111,848 | 204,167 | 111,848 |
| set | retained | 100,000 | fold-full | 100,000 / keys | 1 | 65,284,593 | 65,192,274 | 652.85 | 651.92 |
| set | retained | 100,000 | for-each-full | 100,000 / keys | 1 | 65,884,684 | 65,792,365 | 658.85 | 657.92 |
| set | retained | 100,000 | from-iter-full | 100,000 / keys | 1 | 5,723,707,677 | 5,723,610,292 | 57,237.08 | 57,236.10 |
| set | retained | 100,000 | get-hit-32 | 32 / keys | 1 | 552,757 | 460,556 | 17,273.66 | 14,392.38 |
| set | retained | 100,000 | get-miss-32 | 32 / keys | 1 | 778,361 | 686,160 | 24,323.78 | 21,442.50 |
| set | retained | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,116,433 | 2,021,092 | 66,138.53 | 63,159.12 |
| set | retained | 100,000 | insert-new-32 | 32 / keys | 1 | 2,696,478 | 2,601,137 | 84,264.94 | 81,285.53 |
| set | retained | 100,000 | insert-new-one | 1 / keys | 1 | 556,733 | 461,247 | 556,733 | 461,247 |
| set | retained | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 2,970,535,510 | 2,970,438,038 | 29,705.36 | 29,704.38 |
| set | retained | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 3,917,257,081 | 3,907,899,453 | 39,172.57 | 39,078.99 |
| set | retained | 100,000 | is-empty | 1 / call | 1 | 104,521 | 12,202 | 104,521 | 12,202 |
| set | retained | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 542,408 | 450,089 | 16,950.25 | 14,065.28 |
| set | retained | 100,000 | iter-full | 100,000 / keys | 1 | 66,485,270 | 66,392,951 | 664.85 | 663.93 |
| set | retained | 100,000 | iter-prefix-32 | 32 / keys | 1 | 378,426 | 286,107 | 11,825.81 | 8,940.84 |
| set | retained | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 563,334 | 471,015 | 17,604.19 | 14,719.22 |
| set | retained | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 71,391,125 | 71,298,806 | 713.91 | 712.99 |
| set | retained | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 566,942 | 474,623 | 17,716.94 | 14,831.97 |
| set | retained | 100,000 | last | 1 / call | 1 | 467,986 | 375,667 | 467,986 | 375,667 |
| set | retained | 100,000 | len | 1 / call | 1 | 104,530 | 12,211 | 104,530 | 12,211 |
| set | retained | 100,000 | new-empty | 1 / call | 1 | 271,028 | 173,657 | 271,028 | 173,657 |
| set | retained | 100,000 | pop-first-32 | 32 / keys | 1 | 3,684,039 | 3,588,553 | 115,126.22 | 112,142.28 |
| set | retained | 100,000 | pop-last-32 | 32 / keys | 1 | 4,788,940 | 4,693,454 | 149,654.38 | 146,670.44 |
| set | retained | 100,000 | populate | 100,000 / entry | 196 | 6,535,103,306 | 6,516,400,550 | 65,351.03 | 65,164.01 |
| set | retained | 100,000 | range-empty | 1 / call | 1 | 365,185 | 272,866 | 365,185 | 272,866 |
| set | retained | 100,000 | range-middle-32 | 32 / keys | 1 | 549,403 | 457,084 | 17,168.84 | 14,283.88 |
| set | retained | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 653,890 | 561,588 | 20,434.06 | 17,549.62 |
| set | retained | 100,000 | read-page-middle-32 | 32 / keys | 1 | 548,624 | 456,322 | 17,144.50 | 14,260.06 |
| set | retained | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 653,389 | 561,102 | 20,418.41 | 17,534.44 |
| set | retained | 100,000 | read-page-zero | 1 / call | 1 | 99,654 | 7,335 | 99,654 | 7,335 |
| set | retained | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,230,206 | 1,134,865 | 38,443.94 | 35,464.53 |
| set | retained | 100,000 | remove-present-32 | 32 / keys | 1 | 3,662,732 | 3,567,391 | 114,460.38 | 111,480.97 |
| set | retained | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 7,843,100,866 | 7,833,743,249 | 78,431.01 | 78,337.43 |
| set | retained | 100,000 | take-miss-32 | 32 / keys | 1 | 1,230,416 | 1,135,075 | 38,450.50 | 35,471.09 |
| set | retained | 100,000 | take-present-32 | 32 / keys | 1 | 3,665,566 | 3,570,225 | 114,548.94 | 111,569.53 |
| set | retained | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,154,707 | 2,059,221 | 67,334.59 | 64,350.66 |
| set | retained | 100,000 | try-extend-new-32 | 32 / keys | 1 | 2,728,053 | 2,632,567 | 85,251.66 | 82,267.72 |
| set | retained | 100,000 | try-fold-full | 100,000 / keys | 1 | 142,785,046 | 142,692,727 | 1,427.85 | 1,426.93 |
| set | retained | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 377,623 | 285,304 | 11,800.72 | 8,915.75 |
| set | retained | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 565,771 | 473,452 | 17,680.34 | 14,795.38 |
| set | retained | 100,000 | union-half-overlap | 100,000 / keys | 1 | 8,815,061,148 | 8,814,963,676 | 88,150.61 | 88,149.64 |
| set | retained | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 10,942,815,971 | 10,924,100,715 | 54,714.08 | 54,620.50 |
| set | stable | 100 | all-false-first | 1 / keys | 1 | 209,355 | 116,578 | 209,355 | 116,578 |
| set | stable | 100 | all-true-full | 100 / keys | 1 | 264,896 | 172,119 | 2,648.96 | 1,721.19 |
| set | stable | 100 | any-first | 1 / keys | 1 | 209,337 | 116,560 | 209,337 | 116,560 |
| set | stable | 100 | any-miss | 100 / keys | 1 | 264,876 | 172,099 | 2,648.76 | 1,720.99 |
| set | stable | 100 | clear-full-bounded | 100 / keys | 1 | 6,485,439 | 6,389,506 | 64,854.39 | 63,895.06 |
| set | stable | 100 | clear-prefix-32 | 32 / keys | 1 | 2,945,856 | 2,849,923 | 92,058 | 89,060.09 |
| set | stable | 100 | clear-zero | 1 / call | 1 | 183,741 | 87,925 | 183,741 | 87,925 |
| set | stable | 100 | contains-hit-32 | 32 / keys | 1 | 620,044 | 527,267 | 19,376.38 | 16,477.09 |
| set | stable | 100 | contains-miss-32 | 32 / keys | 1 | 708,280 | 615,503 | 22,133.75 | 19,234.47 |
| set | stable | 100 | copied-full | 100 / keys | 1 | 5,589,218 | 5,491,391 | 55,892.18 | 54,913.91 |
| set | stable | 100 | copy-into-full-bounded | 100 / keys | 1 | 5,429,532 | 5,333,599 | 54,295.32 | 53,335.99 |
| set | stable | 100 | difference-half-overlap | 100 / keys | 1 | 3,015,262 | 2,917,321 | 30,152.62 | 29,173.21 |
| set | stable | 100 | difference-into-half-overlap-bounded | 100 / keys | 1 | 4,084,712 | 3,988,779 | 40,847.12 | 39,887.79 |
| set | stable | 100 | extend-existing-32 | 32 / keys | 1 | 1,783,042 | 1,687,243 | 55,720.06 | 52,726.34 |
| set | stable | 100 | extend-new-32 | 32 / keys | 1 | 2,100,543 | 2,004,744 | 65,641.97 | 62,648.25 |
| set | stable | 100 | find-first | 1 / keys | 1 | 209,303 | 116,526 | 209,303 | 116,526 |
| set | stable | 100 | find-last | 100 / keys | 1 | 264,557 | 171,780 | 2,645.57 | 1,717.80 |
| set | stable | 100 | find-miss | 100 / keys | 1 | 264,645 | 171,868 | 2,646.45 | 1,718.68 |
| set | stable | 100 | first | 1 / call | 1 | 209,704 | 116,927 | 209,704 | 116,927 |
| set | stable | 100 | fold-full | 100 / keys | 1 | 263,880 | 171,103 | 2,638.80 | 1,711.03 |
| set | stable | 100 | for-each-full | 100 / keys | 1 | 264,571 | 171,794 | 2,645.71 | 1,717.94 |
| set | stable | 100 | from-iter-full | 100 / keys | 1 | 5,395,317 | 5,297,485 | 53,953.17 | 52,974.85 |
| set | stable | 100 | get-hit-32 | 32 / keys | 1 | 619,411 | 526,634 | 19,356.59 | 16,457.31 |
| set | stable | 100 | get-miss-32 | 32 / keys | 1 | 707,231 | 614,454 | 22,100.97 | 19,201.69 |
| set | stable | 100 | insert-existing-32 | 32 / keys | 1 | 1,765,084 | 1,669,171 | 55,158.88 | 52,161.59 |
| set | stable | 100 | insert-new-32 | 32 / keys | 1 | 2,083,684 | 1,987,771 | 65,115.12 | 62,117.84 |
| set | stable | 100 | insert-new-one | 1 / keys | 1 | 393,963 | 298,030 | 393,963 | 298,030 |
| set | stable | 100 | intersection-half-overlap | 100 / keys | 1 | 3,026,576 | 2,928,635 | 30,265.76 | 29,286.35 |
| set | stable | 100 | intersection-into-half-overlap-bounded | 100 / keys | 1 | 4,033,360 | 3,937,427 | 40,333.60 | 39,374.27 |
| set | stable | 100 | is-empty | 1 / call | 1 | 185,456 | 92,807 | 185,456 | 92,807 |
| set | stable | 100 | iter-from-75pct-32 | 25 / keys | 1 | 220,901 | 128,124 | 8,836.04 | 5,124.96 |
| set | stable | 100 | iter-full | 100 / keys | 1 | 265,757 | 172,980 | 2,657.57 | 1,729.80 |
| set | stable | 100 | iter-prefix-32 | 32 / keys | 1 | 224,029 | 131,252 | 7,000.91 | 4,101.62 |
| set | stable | 100 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 231,455 | 138,678 | 7,232.97 | 4,333.69 |
| set | stable | 100 | iter-reverse-full | 100 / keys | 1 | 273,004 | 180,227 | 2,730.04 | 1,802.27 |
| set | stable | 100 | iter-reverse-prefix-32 | 32 / keys | 1 | 227,053 | 134,276 | 7,095.41 | 4,196.12 |
| set | stable | 100 | last | 1 / call | 1 | 213,912 | 121,135 | 213,912 | 121,135 |
| set | stable | 100 | len | 1 / call | 1 | 185,465 | 92,816 | 185,465 | 92,816 |
| set | stable | 100 | new-empty | 1 / call | 1 | 425,782 | 328,081 | 425,782 | 328,081 |
| set | stable | 100 | pop-first-32 | 32 / keys | 1 | 2,909,948 | 2,814,015 | 90,935.88 | 87,937.97 |
| set | stable | 100 | pop-last-32 | 32 / keys | 1 | 2,888,757 | 2,792,824 | 90,273.66 | 87,275.75 |
| set | stable | 100 | populate | 100 / entry | 1 | 5,256,552 | 5,160,804 | 52,565.52 | 51,608.04 |
| set | stable | 100 | range-empty | 1 / call | 1 | 209,352 | 116,575 | 209,352 | 116,575 |
| set | stable | 100 | range-middle-32 | 32 / keys | 1 | 236,699 | 143,922 | 7,396.84 | 4,497.56 |
| set | stable | 100 | range-reverse-middle-32 | 32 / keys | 1 | 242,790 | 150,013 | 7,587.19 | 4,687.91 |
| set | stable | 100 | read-page-middle-32 | 32 / keys | 1 | 236,274 | 143,497 | 7,383.56 | 4,484.28 |
| set | stable | 100 | read-page-reverse-middle-32 | 32 / keys | 1 | 243,024 | 150,247 | 7,594.50 | 4,695.22 |
| set | stable | 100 | read-page-zero | 1 / call | 1 | 180,709 | 88,060 | 180,709 | 88,060 |
| set | stable | 100 | remove-miss-32 | 32 / keys | 1 | 1,027,175 | 931,262 | 32,099.22 | 29,101.94 |
| set | stable | 100 | remove-present-32 | 32 / keys | 1 | 2,912,416 | 2,816,503 | 91,013 | 88,015.72 |
| set | stable | 100 | retain-even-full-bounded | 100 / keys | 1 | 4,271,007 | 4,175,074 | 42,710.07 | 41,750.74 |
| set | stable | 100 | take-miss-32 | 32 / keys | 1 | 1,027,353 | 931,440 | 32,104.78 | 29,107.50 |
| set | stable | 100 | take-present-32 | 32 / keys | 1 | 2,915,218 | 2,819,305 | 91,100.56 | 88,103.28 |
| set | stable | 100 | try-extend-existing-32 | 32 / keys | 1 | 1,782,878 | 1,687,079 | 55,714.94 | 52,721.22 |
| set | stable | 100 | try-extend-new-32 | 32 / keys | 1 | 2,100,830 | 2,005,031 | 65,650.94 | 62,657.22 |
| set | stable | 100 | try-fold-full | 100 / keys | 1 | 341,833 | 249,056 | 3,418.33 | 2,490.56 |
| set | stable | 100 | try-next-prefix-32 | 32 / keys | 1 | 223,226 | 130,449 | 6,975.81 | 4,076.53 |
| set | stable | 100 | try-next-reverse-prefix-32 | 32 / keys | 1 | 225,661 | 132,884 | 7,051.91 | 4,152.62 |
| set | stable | 100 | union-half-overlap | 100 / keys | 1 | 8,657,266 | 8,559,325 | 86,572.66 | 85,593.25 |
| set | stable | 100 | union-half-overlap-bounded | 200 / keys | 2 | 10,899,985 | 10,708,119 | 54,499.93 | 53,540.60 |
| set | stable | 10,000 | all-false-first | 1 / keys | 1 | 293,864 | 201,087 | 293,864 | 201,087 |
| set | stable | 10,000 | all-true-full | 10,000 / keys | 1 | 7,136,128 | 7,043,351 | 713.61 | 704.34 |
| set | stable | 10,000 | any-first | 1 / keys | 1 | 293,846 | 201,069 | 293,846 | 201,069 |
| set | stable | 10,000 | any-miss | 10,000 / keys | 1 | 7,136,108 | 7,043,331 | 713.61 | 704.33 |
| set | stable | 10,000 | clear-full-bounded | 10,000 / keys | 10 | 1,114,294,628 | 1,113,335,298 | 111,429.46 | 111,333.53 |
| set | stable | 10,000 | clear-prefix-32 | 32 / keys | 1 | 3,941,804 | 3,845,871 | 123,181.38 | 120,183.47 |
| set | stable | 10,000 | clear-zero | 1 / call | 1 | 183,861 | 88,045 | 183,861 | 88,045 |
| set | stable | 10,000 | contains-hit-32 | 32 / keys | 1 | 930,438 | 837,779 | 29,076.19 | 26,180.59 |
| set | stable | 10,000 | contains-miss-32 | 32 / keys | 1 | 1,207,832 | 1,115,173 | 37,744.75 | 34,849.16 |
| set | stable | 10,000 | copied-full | 10,000 / keys | 1 | 671,207,528 | 671,109,696 | 67,120.75 | 67,110.97 |
| set | stable | 10,000 | copy-into-full-bounded | 10,000 / keys | 10 | 675,520,261 | 674,560,931 | 67,552.03 | 67,456.09 |
| set | stable | 10,000 | difference-half-overlap | 10,000 / keys | 1 | 335,125,550 | 335,027,609 | 33,512.56 | 33,502.76 |
| set | stable | 10,000 | difference-into-half-overlap-bounded | 10,000 / keys | 10 | 507,002,830 | 506,043,500 | 50,700.28 | 50,604.35 |
| set | stable | 10,000 | extend-existing-32 | 32 / keys | 1 | 2,211,228 | 2,115,295 | 69,100.88 | 66,102.97 |
| set | stable | 10,000 | extend-new-32 | 32 / keys | 1 | 2,953,082 | 2,857,149 | 92,283.81 | 89,285.91 |
| set | stable | 10,000 | find-first | 1 / keys | 1 | 293,812 | 201,035 | 293,812 | 201,035 |
| set | stable | 10,000 | find-last | 10,000 / keys | 1 | 7,115,989 | 7,023,212 | 711.60 | 702.32 |
| set | stable | 10,000 | find-miss | 10,000 / keys | 1 | 7,116,077 | 7,023,300 | 711.61 | 702.33 |
| set | stable | 10,000 | first | 1 / call | 1 | 294,213 | 201,436 | 294,213 | 201,436 |
| set | stable | 10,000 | fold-full | 10,000 / keys | 1 | 7,105,292 | 7,012,515 | 710.53 | 701.25 |
| set | stable | 10,000 | for-each-full | 10,000 / keys | 1 | 7,165,383 | 7,072,606 | 716.54 | 707.26 |
| set | stable | 10,000 | from-iter-full | 10,000 / keys | 1 | 660,966,737 | 660,868,905 | 66,096.67 | 66,086.89 |
| set | stable | 10,000 | get-hit-32 | 32 / keys | 1 | 930,061 | 837,402 | 29,064.41 | 26,168.81 |
| set | stable | 10,000 | get-miss-32 | 32 / keys | 1 | 1,207,039 | 1,114,380 | 37,719.97 | 34,824.38 |
| set | stable | 10,000 | insert-existing-32 | 32 / keys | 1 | 2,214,818 | 2,119,019 | 69,213.06 | 66,219.34 |
| set | stable | 10,000 | insert-new-32 | 32 / keys | 1 | 2,944,332 | 2,848,533 | 92,010.38 | 89,016.66 |
| set | stable | 10,000 | insert-new-one | 1 / keys | 1 | 570,922 | 474,989 | 570,922 | 474,989 |
| set | stable | 10,000 | intersection-half-overlap | 10,000 / keys | 1 | 335,038,959 | 334,941,018 | 33,503.90 | 33,494.10 |
| set | stable | 10,000 | intersection-into-half-overlap-bounded | 10,000 / keys | 10 | 509,797,257 | 508,837,927 | 50,979.73 | 50,883.79 |
| set | stable | 10,000 | is-empty | 1 / call | 1 | 185,576 | 92,927 | 185,576 | 92,927 |
| set | stable | 10,000 | iter-from-75pct-32 | 32 / keys | 1 | 320,738 | 227,961 | 10,023.06 | 7,123.78 |
| set | stable | 10,000 | iter-full | 10,000 / keys | 1 | 7,225,969 | 7,133,192 | 722.60 | 713.32 |
| set | stable | 10,000 | iter-prefix-32 | 32 / keys | 1 | 308,837 | 216,060 | 9,651.16 | 6,751.88 |
| set | stable | 10,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 377,680 | 284,903 | 11,802.50 | 8,903.22 |
| set | stable | 10,000 | iter-reverse-full | 10,000 / keys | 1 | 7,736,246 | 7,643,469 | 773.62 | 764.35 |
| set | stable | 10,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 366,870 | 274,093 | 11,464.69 | 8,565.41 |
| set | stable | 10,000 | last | 1 / call | 1 | 350,497 | 257,720 | 350,497 | 257,720 |
| set | stable | 10,000 | len | 1 / call | 1 | 185,585 | 92,936 | 185,585 | 92,936 |
| set | stable | 10,000 | new-empty | 1 / call | 1 | 426,003 | 328,201 | 426,003 | 328,201 |
| set | stable | 10,000 | pop-first-32 | 32 / keys | 1 | 3,944,872 | 3,848,939 | 123,277.25 | 120,279.34 |
| set | stable | 10,000 | pop-last-32 | 32 / keys | 1 | 3,908,325 | 3,812,392 | 122,135.16 | 119,137.25 |
| set | stable | 10,000 | populate | 10,000 / entry | 20 | 635,617,817 | 633,702,847 | 63,561.78 | 63,370.28 |
| set | stable | 10,000 | range-empty | 1 / call | 1 | 298,760 | 205,983 | 298,760 | 205,983 |
| set | stable | 10,000 | range-middle-32 | 32 / keys | 1 | 320,453 | 227,676 | 10,014.16 | 7,114.88 |
| set | stable | 10,000 | range-reverse-middle-32 | 32 / keys | 1 | 374,496 | 281,736 | 11,703 | 8,804.25 |
| set | stable | 10,000 | read-page-middle-32 | 32 / keys | 1 | 319,608 | 226,863 | 9,987.75 | 7,089.47 |
| set | stable | 10,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 373,995 | 281,250 | 11,687.34 | 8,789.06 |
| set | stable | 10,000 | read-page-zero | 1 / call | 1 | 180,709 | 88,060 | 180,709 | 88,060 |
| set | stable | 10,000 | remove-miss-32 | 32 / keys | 1 | 1,673,156 | 1,577,357 | 52,286.12 | 49,292.41 |
| set | stable | 10,000 | remove-present-32 | 32 / keys | 1 | 3,939,596 | 3,843,797 | 123,112.38 | 120,118.66 |
| set | stable | 10,000 | retain-even-full-bounded | 10,000 / keys | 10 | 795,269,606 | 794,310,276 | 79,526.96 | 79,431.03 |
| set | stable | 10,000 | take-miss-32 | 32 / keys | 1 | 1,673,366 | 1,577,567 | 52,292.69 | 49,298.97 |
| set | stable | 10,000 | take-present-32 | 32 / keys | 1 | 3,942,430 | 3,846,631 | 123,200.94 | 120,207.22 |
| set | stable | 10,000 | try-extend-existing-32 | 32 / keys | 1 | 2,251,279 | 2,155,346 | 70,352.47 | 67,354.56 |
| set | stable | 10,000 | try-extend-new-32 | 32 / keys | 1 | 2,969,385 | 2,873,452 | 92,793.28 | 89,795.38 |
| set | stable | 10,000 | try-fold-full | 10,000 / keys | 1 | 14,855,745 | 14,762,968 | 1,485.57 | 1,476.30 |
| set | stable | 10,000 | try-next-prefix-32 | 32 / keys | 1 | 308,034 | 215,257 | 9,626.06 | 6,726.78 |
| set | stable | 10,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 365,699 | 272,922 | 11,428.09 | 8,528.81 |
| set | stable | 10,000 | union-half-overlap | 10,000 / keys | 1 | 1,019,930,412 | 1,019,832,471 | 101,993.04 | 101,983.25 |
| set | stable | 10,000 | union-half-overlap-bounded | 20,000 / keys | 20 | 1,265,185,481 | 1,263,266,821 | 63,259.27 | 63,163.34 |
| set | stable | 100,000 | all-false-first | 1 / keys | 1 | 297,061 | 204,284 | 297,061 | 204,284 |
| set | stable | 100,000 | all-true-full | 100,000 / keys | 1 | 69,154,928 | 69,062,151 | 691.55 | 690.62 |
| set | stable | 100,000 | any-first | 1 / keys | 1 | 297,043 | 204,266 | 297,043 | 204,266 |
| set | stable | 100,000 | any-miss | 100,000 / keys | 1 | 69,154,908 | 69,062,131 | 691.55 | 690.62 |
| set | stable | 100,000 | clear-full-bounded | 100,000 / keys | 98 | 12,211,910,348 | 12,202,508,914 | 122,119.10 | 122,025.09 |
| set | stable | 100,000 | clear-prefix-32 | 32 / keys | 1 | 4,238,201 | 4,142,268 | 132,443.78 | 129,445.88 |
| set | stable | 100,000 | clear-zero | 1 / call | 1 | 183,861 | 88,045 | 183,861 | 88,045 |
| set | stable | 100,000 | contains-hit-32 | 32 / keys | 1 | 1,055,380 | 962,721 | 32,980.62 | 30,085.03 |
| set | stable | 100,000 | contains-miss-32 | 32 / keys | 1 | 1,201,400 | 1,108,741 | 37,543.75 | 34,648.16 |
| set | stable | 100,000 | copied-full | 100,000 / keys | 1 | 6,948,990,427 | 6,948,892,590 | 69,489.90 | 69,488.93 |
| set | stable | 100,000 | copy-into-full-bounded | 100,000 / keys | 98 | 6,897,054,149 | 6,887,652,715 | 68,970.54 | 68,876.53 |
| set | stable | 100,000 | difference-half-overlap | 100,000 / keys | 1 | 3,497,579,709 | 3,497,481,768 | 34,975.80 | 34,974.82 |
| set | stable | 100,000 | difference-into-half-overlap-bounded | 100,000 / keys | 98 | 5,211,686,447 | 5,202,285,013 | 52,116.86 | 52,022.85 |
| set | stable | 100,000 | extend-existing-32 | 32 / keys | 1 | 2,610,523 | 2,514,590 | 81,578.84 | 78,580.94 |
| set | stable | 100,000 | extend-new-32 | 32 / keys | 1 | 3,199,833 | 3,103,900 | 99,994.78 | 96,996.88 |
| set | stable | 100,000 | find-first | 1 / keys | 1 | 297,009 | 204,232 | 297,009 | 204,232 |
| set | stable | 100,000 | find-last | 100,000 / keys | 1 | 68,954,789 | 68,862,012 | 689.55 | 688.62 |
| set | stable | 100,000 | find-miss | 100,000 / keys | 1 | 68,954,877 | 68,862,100 | 689.55 | 688.62 |
| set | stable | 100,000 | first | 1 / call | 1 | 297,410 | 204,633 | 297,410 | 204,633 |
| set | stable | 100,000 | fold-full | 100,000 / keys | 1 | 68,854,092 | 68,761,315 | 688.54 | 687.61 |
| set | stable | 100,000 | for-each-full | 100,000 / keys | 1 | 69,454,183 | 69,361,406 | 694.54 | 693.61 |
| set | stable | 100,000 | from-iter-full | 100,000 / keys | 1 | 6,771,740,237 | 6,771,642,405 | 67,717.40 | 67,716.42 |
| set | stable | 100,000 | get-hit-32 | 32 / keys | 1 | 1,055,003 | 962,344 | 32,968.84 | 30,073.25 |
| set | stable | 100,000 | get-miss-32 | 32 / keys | 1 | 1,200,607 | 1,107,948 | 37,518.97 | 34,623.38 |
| set | stable | 100,000 | insert-existing-32 | 32 / keys | 1 | 2,615,703 | 2,519,904 | 81,740.72 | 78,747 |
| set | stable | 100,000 | insert-new-32 | 32 / keys | 1 | 3,197,620 | 3,101,821 | 99,925.62 | 96,931.91 |
| set | stable | 100,000 | insert-new-one | 1 / keys | 1 | 569,872 | 473,939 | 569,872 | 473,939 |
| set | stable | 100,000 | intersection-half-overlap | 100,000 / keys | 1 | 3,497,215,720 | 3,497,117,779 | 34,972.16 | 34,971.18 |
| set | stable | 100,000 | intersection-into-half-overlap-bounded | 100,000 / keys | 98 | 5,252,279,256 | 5,242,877,822 | 52,522.79 | 52,428.78 |
| set | stable | 100,000 | is-empty | 1 / call | 1 | 185,576 | 92,927 | 185,576 | 92,927 |
| set | stable | 100,000 | iter-from-75pct-32 | 32 / keys | 1 | 317,219 | 224,442 | 9,913.09 | 7,013.81 |
| set | stable | 100,000 | iter-full | 100,000 / keys | 1 | 70,054,769 | 69,961,992 | 700.55 | 699.62 |
| set | stable | 100,000 | iter-prefix-32 | 32 / keys | 1 | 312,453 | 219,676 | 9,764.16 | 6,864.88 |
| set | stable | 100,000 | iter-reverse-from-75pct-32 | 32 / keys | 1 | 417,361 | 324,584 | 13,042.53 | 10,143.25 |
| set | stable | 100,000 | iter-reverse-full | 100,000 / keys | 1 | 75,232,986 | 75,140,209 | 752.33 | 751.40 |
| set | stable | 100,000 | iter-reverse-prefix-32 | 32 / keys | 1 | 420,969 | 328,192 | 13,155.28 | 10,256 |
| set | stable | 100,000 | last | 1 / call | 1 | 401,229 | 308,452 | 401,229 | 308,452 |
| set | stable | 100,000 | len | 1 / call | 1 | 185,585 | 92,936 | 185,585 | 92,936 |
| set | stable | 100,000 | new-empty | 1 / call | 1 | 426,003 | 328,201 | 426,003 | 328,201 |
| set | stable | 100,000 | pop-first-32 | 32 / keys | 1 | 4,233,591 | 4,137,658 | 132,299.72 | 129,301.81 |
| set | stable | 100,000 | pop-last-32 | 32 / keys | 1 | 5,382,646 | 5,286,713 | 168,207.69 | 165,209.78 |
| set | stable | 100,000 | populate | 100,000 / entry | 196 | 7,610,828,211 | 7,592,061,075 | 76,108.28 | 75,920.61 |
| set | stable | 100,000 | range-empty | 1 / call | 1 | 298,428 | 205,651 | 298,428 | 205,651 |
| set | stable | 100,000 | range-middle-32 | 32 / keys | 1 | 324,214 | 231,437 | 10,131.69 | 7,232.41 |
| set | stable | 100,000 | range-reverse-middle-32 | 32 / keys | 1 | 428,701 | 335,941 | 13,396.91 | 10,498.16 |
| set | stable | 100,000 | read-page-middle-32 | 32 / keys | 1 | 323,435 | 230,675 | 10,107.34 | 7,208.59 |
| set | stable | 100,000 | read-page-reverse-middle-32 | 32 / keys | 1 | 428,200 | 335,455 | 13,381.25 | 10,482.97 |
| set | stable | 100,000 | read-page-zero | 1 / call | 1 | 180,709 | 88,060 | 180,709 | 88,060 |
| set | stable | 100,000 | remove-miss-32 | 32 / keys | 1 | 1,652,452 | 1,556,653 | 51,639.12 | 48,645.41 |
| set | stable | 100,000 | remove-present-32 | 32 / keys | 1 | 4,212,295 | 4,116,496 | 131,634.22 | 128,640.50 |
| set | stable | 100,000 | retain-even-full-bounded | 100,000 / keys | 98 | 8,632,587,366 | 8,623,185,932 | 86,325.87 | 86,231.86 |
| set | stable | 100,000 | take-miss-32 | 32 / keys | 1 | 1,652,662 | 1,556,863 | 51,645.69 | 48,651.97 |
| set | stable | 100,000 | take-present-32 | 32 / keys | 1 | 4,215,129 | 4,119,330 | 131,722.78 | 128,729.06 |
| set | stable | 100,000 | try-extend-existing-32 | 32 / keys | 1 | 2,653,966 | 2,558,033 | 82,936.44 | 79,938.53 |
| set | stable | 100,000 | try-extend-new-32 | 32 / keys | 1 | 3,229,184 | 3,133,251 | 100,912 | 97,914.09 |
| set | stable | 100,000 | try-fold-full | 100,000 / keys | 1 | 146,354,545 | 146,261,768 | 1,463.55 | 1,462.62 |
| set | stable | 100,000 | try-next-prefix-32 | 32 / keys | 1 | 311,650 | 218,873 | 9,739.06 | 6,839.78 |
| set | stable | 100,000 | try-next-reverse-prefix-32 | 32 / keys | 1 | 419,798 | 327,021 | 13,118.69 | 10,219.41 |
| set | stable | 100,000 | union-half-overlap | 100,000 / keys | 1 | 10,451,566,870 | 10,451,468,929 | 104,515.67 | 104,514.69 |
| set | stable | 100,000 | union-half-overlap-bounded | 200,000 / keys | 196 | 12,869,685,602 | 12,850,882,734 | 64,348.43 | 64,254.41 |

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
- Input JSON SHA-256: `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`; generator SHA-256: `a8358ec442cc0afec0ef60f6ded430483898620cda3d202ea96ea9000401b0f4`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [append-log-retained](artifacts/append-log-retained.wasm) | 1,033,167 | `207e79b2d9ab0c52dec75627ab36e44ddcf07cddc718391e43d0085883df2654` |
| [append-log-stable](artifacts/append-log-stable.wasm) | 1,033,212 | `24dc2f33531c35fce7e681b03d711599c213eaf5e5fb5c8e1505ecf50ca5452b` |
| [blob-retained](artifacts/blob-retained.wasm) | 985,313 | `bb92e1b28b75ae7162517ff7ccd51e02d28e755a9f94508687f9b3626d4ee232` |
| [blob-stable](artifacts/blob-stable.wasm) | 985,337 | `30047abc40d00b306b3740537be207ece49478b86a5cf13874b4187a30108f6e` |
| [cell-retained](artifacts/cell-retained.wasm) | 984,795 | `6fa76ed4f57e48f8df844efd4cd06b11038afbc565bfe48482144350366e91d6` |
| [cell-stable](artifacts/cell-stable.wasm) | 984,840 | `4d831d4115587ca287d958b6e80bc4ed479a824f0d8a36cf76d5b6ba95a94393` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,032,996 | `f4b91fb390f0fe41fa3a925b184676f226ac269016351aa59d7038030e05aa44` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,033,041 | `f41b9b40dd52376609753d096a62aa779e877815ee5f53cdb52d0460472eceab` |
| [history-ring-retained](artifacts/history-ring-retained.wasm) | 1,029,594 | `51cdb6d1b3f8986423ee464201af47d8bab831767a3ae09fbdc02dd80aee3e4e` |
| [history-ring-stable](artifacts/history-ring-stable.wasm) | 1,029,639 | `3e2f8305b4cb5bfecaa0896f6eb9f8f50a105e16c6d0a892024ef06d429842e0` |
| [map-retained](artifacts/map-retained.wasm) | 1,227,740 | `617b926ca0364e8db98b98fde4ba59a23a258cf5d567fe3b3af7e7aed31a5d05` |
| [map-stable](artifacts/map-stable.wasm) | 1,226,788 | `c25e520b6956a9aa5710217ac6a1164001388c05437c10b92e3e3c5864ad383d` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,071,627 | `db52560cccea1745c9c1c6e5430e1c9ea567fa0bf8ba1c9d4301a5aa2ea349bd` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,071,682 | `7a30547430278a5a1092f67dd4313073db6cdb0cebe8a613c0cdc7017f428b02` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,002,442 | `50898ded75641d1f28190bf733614518c89dbd12abe85c6750bc5456964df28e` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,002,466 | `cfe31cf66ccf37f4c5e55198bc16aa230b95edf72e32ff071ba2b4861f363720` |
| [set-retained](artifacts/set-retained.wasm) | 1,151,243 | `8dfb3c906ee69fde4541f04deb84be54f5e612cd41ba3522d83fc54f58e8d690` |
| [set-stable](artifacts/set-stable.wasm) | 1,151,315 | `9d55457f1cd9a98bc8485179fa211a95b78d4f156f87392abf1e525b98d7c2f5` |
