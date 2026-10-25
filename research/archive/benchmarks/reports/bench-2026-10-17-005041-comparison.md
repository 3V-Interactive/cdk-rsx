# Combined Store and collection comparison

Against the exact accepted **2026-10-16 23:40:07** baseline: **1,948 improved, 56 regressed and 0 unchanged body rows**. The full suite covers all nine collection families, both placements, 100/10,000/100,000 sizes and three trials: 2,004 cases / 6,012 verified samples.

These are combined before/after results, not additive attribution to standalone experiments. Case counts weight each workload equally and are not an aggregate application speedup.

Read workloads use immutable Store access **inside the update endpoint `api_measure`**; they do not measure actual query execution. Body includes scope entry/exit but excludes Candid decoding/encoding and host verification/oracles. Inner excludes scope entry/exit. Neither is a whole IC-call cost. Multi-message cases sum bounded calls; batch totals are not single-operation costs.

Candidate body and inner counters repeat exactly across three trials; population memory metrics repeat exactly. [Full per-operation report](bench-2026-10-17-005041.md).

## Every collection family

Counts below are improved / regressed / unchanged, separately for body and inner.

| Collection | Placement | Body rows | Inner rows |
|---|---|---:|---:|
| map | retained | 276 / 0 / 0 | 255 / 21 / 0 |
| map | stable | 276 / 0 / 0 | 205 / 71 / 0 |
| set | retained | 180 / 0 / 0 | 149 / 31 / 0 |
| set | stable | 180 / 0 / 0 | 127 / 53 / 0 |
| deque | retained | 111 / 0 / 0 | 111 / 0 / 0 |
| deque | stable | 111 / 0 / 0 | 111 / 0 / 0 |
| history-ring | retained | 87 / 0 / 0 | 87 / 0 / 0 |
| history-ring | stable | 87 / 0 / 0 | 87 / 0 / 0 |
| append-log | retained | 96 / 0 / 0 | 96 / 0 / 0 |
| append-log | stable | 96 / 0 / 0 | 96 / 0 / 0 |
| node-store | retained | 85 / 8 / 0 | 50 / 43 / 0 |
| node-store | stable | 90 / 3 / 0 | 65 / 28 / 0 |
| rtree | retained | 41 / 25 / 0 | 27 / 39 / 0 |
| rtree | stable | 46 / 20 / 0 | 31 / 35 / 0 |
| cell | retained | 27 / 0 / 0 | 27 / 0 / 0 |
| cell | stable | 27 / 0 / 0 | 27 / 0 / 0 |
| blob | retained | 66 / 0 / 0 | 66 / 0 / 0 |
| blob | stable | 66 / 0 / 0 | 66 / 0 / 0 |

Map points retain their original pre-correction source manifest. The [explicit test-only refreeze proof](../../artifacts/2026-10-17-optimized-store/test-only-refreeze.json) links that build to this full run: only `tests/tree_access.rs` changed; all 18 Wasms, API runner and complete compiler-input audit are identical. The original partial run remains cancelled; its samples are not merged into these results.

## Matched 100,000-entry Map points

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 667,714 | 657,306 | -10,408 | 572,537 | 571,841 | -696 |
| map / retained | 100,000 | lookup-hit position median | 395,563 | 388,999 | -6,564 | 303,422 | 303,364 | -58 |
| map / retained | 100,000 | lookup-miss position median | 357,691 | 351,127 | -6,564 | 265,550 | 265,492 | -58 |
| map / stable | 100,000 | insert-new position median | 717,382 | 626,980 | -90,402 | 621,995 | 541,413 | -80,582 |
| map / stable | 100,000 | lookup-hit position median | 288,970.5 | 202,454.5 | -86,516 | 196,371.5 | 116,717.5 | -79,654 |
| map / stable | 100,000 | lookup-miss position median | 291,168 | 204,652 | -86,516 | 198,569 | 118,915 | -79,654 |
| map / retained | 100,000 | insert-new-batch32-append | 3,210,716 | 2,985,162 | -225,554 | 3,115,550 | 2,899,708 | -215,842 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,583,277 | 3,468,896 | -114,381 | 3,488,111 | 3,383,442 | -104,669 |
| map / retained | 100,000 | insert-new-batch32-scatter | 11,044,213 | 10,722,431 | -321,782 | 10,949,047 | 10,636,977 | -312,070 |
| map / retained | 100,000 | insert-new-rank-99999 | 630,897 | 620,489 | -10,408 | 535,720 | 535,024 | -696 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,095,804 | 1,007,716 | -88,088 | 1,000,627 | 922,251 | -78,376 |
| map / stable | 100,000 | insert-new-batch32-append | 3,728,702 | 3,503,035 | -225,667 | 3,633,326 | 3,417,479 | -215,847 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 4,105,929 | 3,989,708 | -116,221 | 4,010,553 | 3,904,152 | -106,401 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,604,180 | 10,282,531 | -321,649 | 10,508,804 | 10,196,975 | -311,829 |
| map / stable | 100,000 | insert-new-rank-99999 | 723,700 | 633,298 | -90,402 | 628,313 | 547,731 | -80,582 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,270,584 | 1,102,748 | -167,836 | 1,175,197 | 1,017,181 | -158,016 |

Eight hit/insert positions and four misses use a restored, fully verified population before each update. The separate historical split candidate does not assert the current tree shape. Batch 32 rows contain 32 inserts in one call.

Frozen upstream direct/managed stable-memory reference: [matched Map appendix](../../artifacts/2026-10-17-optimized-store/upstream-comparison.md).

## Representative operations at every size

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100 | get_hit_single | 110,553 | 103,989 | -6,564 | 18,234 | 18,176 | -58 |
| map / stable | 100 | get_hit_single | 200,412 | 193,896 | -6,516 | 107,635 | 107,981 | 346 |
| map / retained | 100 | put_new_single | 221,584 | 211,186 | -10,398 | 126,098 | 125,412 | -686 |
| map / stable | 100 | put_new_single | 391,142 | 380,750 | -10,392 | 295,209 | 294,637 | -572 |
| map / retained | 10,000 | get_hit_single | 435,180 | 428,614 | -6,566 | 342,861 | 342,801 | -60 |
| map / stable | 10,000 | get_hit_single | 288,527 | 202,009 | -86,518 | 195,750 | 116,094 | -79,656 |
| map / retained | 10,000 | put_new_single | 708,343 | 697,935 | -10,408 | 612,857 | 612,161 | -696 |
| map / stable | 10,000 | put_new_single | 721,164 | 630,762 | -90,402 | 625,231 | 544,649 | -80,582 |
| map / retained | 100,000 | get_hit_single | 441,223 | 434,657 | -6,566 | 348,904 | 348,844 | -60 |
| map / stable | 100,000 | get_hit_single | 294,570 | 208,052 | -86,518 | 201,793 | 122,137 | -79,656 |
| map / retained | 100,000 | put_new_single | 702,906 | 692,498 | -10,408 | 607,420 | 606,724 | -696 |
| map / stable | 100,000 | put_new_single | 715,727 | 625,325 | -90,402 | 619,794 | 539,212 | -80,582 |
| set / retained | 100 | contains-hit-32 | 309,403 | 303,996 | -5,407 | 217,084 | 218,183 | 1,099 |
| set / stable | 100 | contains-hit-32 | 620,044 | 606,315 | -13,729 | 527,267 | 520,400 | -6,867 |
| set / retained | 100 | insert-new-one | 224,312 | 213,671 | -10,641 | 128,826 | 127,897 | -929 |
| set / stable | 100 | insert-new-one | 393,963 | 383,328 | -10,635 | 298,030 | 297,215 | -815 |
| set / retained | 10,000 | contains-hit-32 | 508,192 | 502,657 | -5,535 | 415,991 | 416,962 | 971 |
| set / stable | 10,000 | contains-hit-32 | 930,438 | 916,829 | -13,609 | 837,779 | 830,784 | -6,995 |
| set / retained | 10,000 | insert-new-one | 557,783 | 547,012 | -10,771 | 462,297 | 461,238 | -1,059 |
| set / stable | 10,000 | insert-new-one | 570,922 | 480,157 | -90,765 | 474,989 | 394,044 | -80,945 |
| set / retained | 100,000 | contains-hit-32 | 553,134 | 547,599 | -5,535 | 460,933 | 461,904 | 971 |
| set / stable | 100,000 | contains-hit-32 | 1,055,380 | 1,041,771 | -13,609 | 962,721 | 955,726 | -6,995 |
| set / retained | 100,000 | insert-new-one | 556,733 | 545,974 | -10,759 | 461,247 | 460,200 | -1,047 |
| set / stable | 100,000 | insert-new-one | 569,872 | 479,119 | -90,753 | 473,939 | 393,006 | -80,933 |
| deque / retained | 100 | get_hit_single | 106,422 | 99,186 | -7,236 | 14,103 | 13,740 | -363 |
| deque / stable | 100 | get_hit_single | 187,405 | 180,057 | -7,348 | 94,756 | 94,389 | -367 |
| deque / retained | 100 | push_back_single | 189,721 | 178,534 | -11,187 | 94,154 | 93,063 | -1,091 |
| deque / stable | 100 | push_back_single | 350,502 | 339,296 | -11,206 | 254,605 | 253,603 | -1,002 |
| deque / retained | 10,000 | get_hit_single | 186,784 | 179,548 | -7,236 | 94,465 | 94,102 | -363 |
| deque / stable | 10,000 | get_hit_single | 187,679 | 180,331 | -7,348 | 95,030 | 94,663 | -367 |
| deque / retained | 10,000 | push_back_single | 359,745 | 349,001 | -10,744 | 264,178 | 263,530 | -648 |
| deque / stable | 10,000 | push_back_single | 519,425 | 508,565 | -10,860 | 423,528 | 422,872 | -656 |
| deque / retained | 100,000 | get_hit_single | 267,146 | 259,910 | -7,236 | 174,827 | 174,464 | -363 |
| deque / stable | 100,000 | get_hit_single | 267,953 | 260,605 | -7,348 | 175,304 | 174,937 | -367 |
| deque / retained | 100,000 | push_back_single | 349,721 | 338,534 | -11,187 | 254,154 | 253,063 | -1,091 |
| deque / stable | 100,000 | push_back_single | 510,502 | 419,296 | -91,206 | 414,605 | 333,603 | -81,002 |
| history-ring / retained | 100 | get_hit_single | 106,420 | 99,184 | -7,236 | 14,101 | 13,738 | -363 |
| history-ring / stable | 100 | get_hit_single | 187,403 | 180,055 | -7,348 | 94,754 | 94,387 | -367 |
| history-ring / retained | 100 | push_overwrite_single | 189,860 | 179,090 | -10,770 | 94,236 | 93,562 | -674 |
| history-ring / stable | 100 | push_overwrite_single | 350,641 | 339,759 | -10,882 | 254,687 | 254,009 | -678 |
| history-ring / retained | 10,000 | get_hit_single | 186,782 | 179,546 | -7,236 | 94,463 | 94,100 | -363 |
| history-ring / stable | 10,000 | get_hit_single | 187,677 | 180,329 | -7,348 | 95,028 | 94,661 | -367 |
| history-ring / retained | 10,000 | push_overwrite_single | 359,841 | 349,108 | -10,733 | 264,217 | 263,580 | -637 |
| history-ring / stable | 10,000 | push_overwrite_single | 519,521 | 508,672 | -10,849 | 423,567 | 422,922 | -645 |
| history-ring / retained | 100,000 | get_hit_single | 267,144 | 259,908 | -7,236 | 174,825 | 174,462 | -363 |
| history-ring / stable | 100,000 | get_hit_single | 267,951 | 260,603 | -7,348 | 175,302 | 174,935 | -367 |
| history-ring / retained | 100,000 | push_overwrite_single | 349,860 | 339,090 | -10,770 | 254,236 | 253,562 | -674 |
| history-ring / stable | 100,000 | push_overwrite_single | 510,641 | 499,759 | -10,882 | 414,687 | 414,009 | -678 |
| append-log / retained | 100 | get_hit_single | 106,442 | 99,206 | -7,236 | 14,123 | 13,760 | -363 |
| append-log / stable | 100 | get_hit_single | 187,425 | 180,077 | -7,348 | 94,776 | 94,409 | -367 |
| append-log / retained | 100 | append_single | 190,565 | 179,378 | -11,187 | 94,951 | 93,860 | -1,091 |
| append-log / stable | 100 | append_single | 351,346 | 340,140 | -11,206 | 255,402 | 254,400 | -1,002 |
| append-log / retained | 10,000 | get_hit_single | 186,804 | 179,568 | -7,236 | 94,485 | 94,122 | -363 |
| append-log / stable | 10,000 | get_hit_single | 187,699 | 180,351 | -7,348 | 95,050 | 94,683 | -367 |
| append-log / retained | 10,000 | append_single | 360,589 | 349,845 | -10,744 | 264,975 | 264,327 | -648 |
| append-log / stable | 10,000 | append_single | 520,269 | 509,409 | -10,860 | 424,325 | 423,669 | -656 |
| append-log / retained | 100,000 | get_hit_single | 267,166 | 259,930 | -7,236 | 174,847 | 174,484 | -363 |
| append-log / stable | 100,000 | get_hit_single | 267,973 | 260,625 | -7,348 | 175,324 | 174,957 | -367 |
| append-log / retained | 100,000 | append_single | 350,565 | 339,378 | -11,187 | 254,951 | 253,860 | -1,091 |
| append-log / stable | 100,000 | append_single | 511,346 | 420,140 | -91,206 | 415,402 | 334,400 | -81,002 |
| node-store / retained | 100 | get-single | 111,190 | 104,637 | -6,553 | 18,871 | 18,824 | -47 |
| node-store / stable | 100 | get-single | 201,002 | 194,838 | -6,164 | 108,225 | 108,923 | 698 |
| node-store / retained | 100 | insert-single | 233,503 | 222,889 | -10,614 | 137,716 | 136,814 | -902 |
| node-store / stable | 100 | insert-single | 402,729 | 392,027 | -10,702 | 306,356 | 305,722 | -634 |
| node-store / retained | 10,000 | get-single | 355,162 | 348,581 | -6,581 | 262,583 | 262,524 | -59 |
| node-store / stable | 10,000 | get-single | 288,689 | 202,775 | -85,914 | 195,666 | 116,350 | -79,316 |
| node-store / retained | 10,000 | insert-single | 994,036 | 866,074 | -127,962 | 897,867 | 779,621 | -118,246 |
| node-store / stable | 10,000 | insert-single | 1,167,103 | 956,360 | -210,743 | 1,070,589 | 869,672 | -200,917 |
| node-store / retained | 100,000 | get-single | 432,562 | 425,892 | -6,670 | 340,003 | 339,842 | -161 |
| node-store / stable | 100,000 | get-single | 286,459 | 200,196 | -86,263 | 193,423 | 113,777 | -79,646 |
| node-store / retained | 100,000 | insert-single | 938,724 | 856,512 | -82,212 | 842,575 | 770,079 | -72,496 |
| node-store / stable | 100,000 | insert-single | 1,127,991 | 954,516 | -173,475 | 1,031,359 | 867,723 | -163,636 |
| rtree / retained | 100 | search-point-hit | 128,191 | 121,353 | -6,838 | 35,872 | 35,540 | -332 |
| rtree / stable | 100 | search-point-hit | 212,870 | 206,745 | -6,125 | 120,076 | 120,565 | 489 |
| rtree / retained | 100 | insert-single | 218,443 | 208,237 | -10,206 | 122,835 | 122,341 | -494 |
| rtree / stable | 100 | insert-single | 381,865 | 372,055 | -9,810 | 285,813 | 285,851 | 38 |
| rtree / retained | 10,000 | search-point-hit | 959,150 | 958,535 | -615 | 865,999 | 871,890 | 5,891 |
| rtree / stable | 10,000 | search-point-hit | 1,051,748 | 738,699 | -313,049 | 958,387 | 651,683 | -306,704 |
| rtree / retained | 10,000 | insert-single | 1,055,455 | 1,045,522 | -9,933 | 959,847 | 959,626 | -221 |
| rtree / stable | 10,000 | insert-single | 1,139,831 | 1,130,136 | -9,695 | 1,043,779 | 1,044,018 | 239 |
| rtree / retained | 100,000 | search-point-hit | 2,347,712 | 2,348,984 | 1,272 | 2,254,217 | 2,262,167 | 7,950 |
| rtree / stable | 100,000 | search-point-hit | 2,531,866 | 1,832,918 | -698,948 | 2,438,161 | 1,745,730 | -692,431 |
| rtree / retained | 100,000 | insert-single | 1,236,252 | 1,225,010 | -11,242 | 1,140,644 | 1,139,114 | -1,530 |
| rtree / stable | 100,000 | insert-single | 1,320,433 | 1,309,468 | -10,965 | 1,224,381 | 1,223,350 | -1,031 |
| cell / retained | 100 | get | 109,475 | 101,911 | -7,564 | 17,149 | 16,091 | -1,058 |
| cell / stable | 100 | get | 192,037 | 184,357 | -7,680 | 99,280 | 98,214 | -1,066 |
| cell / retained | 100 | set_same_size | 192,084 | 181,435 | -10,649 | 96,582 | 95,645 | -937 |
| cell / stable | 100 | set_same_size | 352,888 | 342,123 | -10,765 | 257,056 | 256,111 | -945 |
| cell / retained | 10,000 | get | 288,109 | 280,545 | -7,564 | 195,783 | 194,725 | -1,058 |
| cell / stable | 10,000 | get | 390,300 | 382,620 | -7,680 | 297,516 | 296,450 | -1,066 |
| cell / retained | 10,000 | set_same_size | 381,475 | 370,826 | -10,649 | 285,685 | 284,748 | -937 |
| cell / stable | 10,000 | set_same_size | 542,504 | 531,739 | -10,765 | 446,270 | 445,325 | -945 |
| cell / retained | 100,000 | get | 1,428,109 | 1,420,545 | -7,564 | 1,335,783 | 1,334,725 | -1,058 |
| cell / stable | 100,000 | get | 2,030,300 | 2,022,620 | -7,680 | 1,937,516 | 1,936,450 | -1,066 |
| cell / retained | 100,000 | set_same_size | 1,291,475 | 1,280,826 | -10,649 | 1,195,685 | 1,194,748 | -937 |
| cell / stable | 100,000 | set_same_size | 1,372,504 | 1,361,739 | -10,765 | 1,276,270 | 1,275,325 | -945 |
| blob / retained | 100 | read_range_middle128 | 114,780 | 106,319 | -8,461 | 22,536 | 20,581 | -1,955 |
| blob / stable | 100 | read_range_middle128 | 195,276 | 186,695 | -8,581 | 102,702 | 100,735 | -1,967 |
| blob / retained | 100 | append_chunk16000 | 404,823 | 392,608 | -12,215 | 309,441 | 306,938 | -2,503 |
| blob / stable | 100 | append_chunk16000 | 564,231 | 551,892 | -12,339 | 468,519 | 466,000 | -2,519 |
| blob / retained | 10,000 | read_range_middle128 | 115,578 | 107,117 | -8,461 | 23,334 | 21,379 | -1,955 |
| blob / stable | 10,000 | read_range_middle128 | 196,074 | 187,493 | -8,581 | 103,500 | 101,533 | -1,967 |
| blob / retained | 10,000 | append_chunk16000 | 404,806 | 392,591 | -12,215 | 309,441 | 306,938 | -2,503 |
| blob / stable | 10,000 | append_chunk16000 | 564,214 | 551,875 | -12,339 | 468,519 | 466,000 | -2,519 |
| blob / retained | 100,000 | read_range_middle128 | 196,332 | 187,871 | -8,461 | 103,834 | 101,879 | -1,955 |
| blob / stable | 100,000 | read_range_middle128 | 276,828 | 268,247 | -8,581 | 184,000 | 182,033 | -1,967 |
| blob / retained | 100,000 | append_chunk16000 | 404,842 | 392,627 | -12,215 | 309,461 | 306,958 | -2,503 |
| blob / stable | 100,000 | append_chunk16000 | 727,402 | 715,063 | -12,339 | 631,691 | 629,172 | -2,519 |

Set hit rows are batches of 32 keys; Cell `get` reads the indicated byte size. Exact operation counts, units and message counts remain in the linked full report/CSV.

## All full-suite regressions in either body or inner

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / stable | 100 | all_false_first | 214,005 | 207,513 | -6,492 | 121,228 | 121,598 | 370 |
| map / stable | 100 | all_true_full | 291,307 | 284,815 | -6,492 | 198,530 | 198,900 | 370 |
| map / stable | 100 | any_first | 214,032 | 207,542 | -6,490 | 121,255 | 121,627 | 372 |
| map / stable | 100 | any_miss_full | 292,226 | 285,736 | -6,490 | 199,449 | 199,821 | 372 |
| map / stable | 100 | collect_seek75_page32 | 240,626 | 234,136 | -6,490 | 147,849 | 148,221 | 372 |
| map / stable | 100 | contains_key_hit | 200,086 | 193,568 | -6,518 | 107,309 | 107,653 | 344 |
| map / stable | 100 | contains_key_miss | 203,137 | 196,619 | -6,518 | 110,360 | 110,704 | 344 |
| map / stable | 100 | cursor_keys_seek75_page32 | 224,939 | 218,449 | -6,490 | 132,162 | 132,534 | 372 |
| map / stable | 100 | cursor_values_seek75_page32 | 234,482 | 227,992 | -6,490 | 141,705 | 142,077 | 372 |
| map / retained | 100 | extend_existing32 | 1,373,985 | 1,364,605 | -9,380 | 1,278,499 | 1,278,831 | 332 |
| map / retained | 100 | extend_mixed32 | 1,382,270 | 1,372,890 | -9,380 | 1,286,784 | 1,287,116 | 332 |
| map / stable | 100 | find_first | 214,022 | 207,532 | -6,490 | 121,245 | 121,617 | 372 |
| map / stable | 100 | find_last | 291,962 | 285,472 | -6,490 | 199,185 | 199,557 | 372 |
| map / stable | 100 | find_middle | 250,483 | 243,993 | -6,490 | 157,706 | 158,078 | 372 |
| map / stable | 100 | find_miss_full | 292,109 | 285,619 | -6,490 | 199,332 | 199,704 | 372 |
| map / stable | 100 | first | 214,522 | 208,032 | -6,490 | 121,745 | 122,117 | 372 |
| map / stable | 100 | fold | 300,133 | 293,643 | -6,490 | 207,356 | 207,728 | 372 |
| map / stable | 100 | for_each | 292,293 | 285,803 | -6,490 | 199,516 | 199,888 | 372 |
| map / retained | 100 | get_hit_batch32 | 349,255 | 343,652 | -5,603 | 256,936 | 257,839 | 903 |
| map / stable | 100 | get_hit_single | 200,412 | 193,896 | -6,516 | 107,635 | 107,981 | 346 |
| map / stable | 100 | get_key_value_hit | 200,486 | 193,990 | -6,496 | 107,709 | 108,075 | 366 |
| map / stable | 100 | get_key_value_miss | 203,057 | 196,561 | -6,496 | 110,280 | 110,646 | 366 |
| map / stable | 100 | get_miss_single | 202,966 | 196,450 | -6,516 | 110,189 | 110,535 | 346 |
| map / retained | 100 | is_empty | 104,532 | 97,983 | -6,549 | 12,213 | 12,537 | 324 |
| map / stable | 100 | is_empty | 185,583 | 178,922 | -6,661 | 92,925 | 93,245 | 320 |
| map / stable | 100 | iter_from_seek75_page32 | 234,649 | 228,159 | -6,490 | 141,872 | 142,244 | 372 |
| map / stable | 100 | iter_full | 294,051 | 287,561 | -6,490 | 201,274 | 201,646 | 372 |
| map / stable | 100 | iter_prefix32 | 234,717 | 228,227 | -6,490 | 141,940 | 142,312 | 372 |
| map / stable | 100 | keys_full | 261,738 | 255,248 | -6,490 | 168,961 | 169,333 | 372 |
| map / stable | 100 | keys_prefix32 | 222,996 | 216,506 | -6,490 | 130,219 | 130,591 | 372 |
| map / stable | 100 | keys_range_seek75_page32 | 226,258 | 219,768 | -6,490 | 133,481 | 133,853 | 372 |
| map / stable | 100 | keys_try_next_seek75_page32 | 225,968 | 219,478 | -6,490 | 133,191 | 133,563 | 372 |
| map / retained | 100 | len | 104,530 | 97,981 | -6,549 | 12,211 | 12,535 | 324 |
| map / stable | 100 | len | 185,581 | 178,920 | -6,661 | 92,923 | 93,243 | 320 |
| map / retained | 100 | new | 258,897 | 249,104 | -9,793 | 161,539 | 161,842 | 303 |
| map / stable | 100 | new | 416,447 | 406,526 | -9,921 | 318,645 | 318,928 | 283 |
| map / stable | 100 | range_seek75_page32 | 243,076 | 236,586 | -6,490 | 150,299 | 150,671 | 372 |
| map / stable | 100 | read_keys_seek75_page32 | 226,028 | 219,538 | -6,490 | 133,251 | 133,623 | 372 |
| map / stable | 100 | read_page_seek75_page32 | 242,351 | 235,861 | -6,490 | 149,574 | 149,946 | 372 |
| map / retained | 100 | storage | 103,045 | 96,496 | -6,549 | 10,726 | 11,050 | 324 |
| map / stable | 100 | storage | 184,096 | 177,435 | -6,661 | 91,438 | 91,758 | 320 |
| map / stable | 100 | try_fold_full | 392,199 | 385,709 | -6,490 | 299,422 | 299,794 | 372 |
| map / stable | 100 | try_fold_prefix32 | 266,361 | 259,871 | -6,490 | 173,584 | 173,956 | 372 |
| map / stable | 100 | try_next_key_seek75_page32 | 224,460 | 217,970 | -6,490 | 131,683 | 132,055 | 372 |
| map / stable | 100 | try_next_seek75_page32 | 234,152 | 227,662 | -6,490 | 141,375 | 141,747 | 372 |
| map / stable | 100 | values_full | 293,117 | 286,627 | -6,490 | 200,340 | 200,712 | 372 |
| map / stable | 100 | values_prefix32 | 234,123 | 227,633 | -6,490 | 141,346 | 141,718 | 372 |
| map / stable | 100 | values_try_next_seek75_page32 | 234,009 | 227,519 | -6,490 | 141,232 | 141,604 | 372 |
| map / stable | 10,000 | all_true_full | 10,139,526 | 10,133,034 | -6,492 | 10,046,749 | 10,047,119 | 370 |
| map / stable | 10,000 | any_miss_full | 10,229,545 | 10,223,055 | -6,490 | 10,136,768 | 10,137,140 | 372 |
| map / retained | 10,000 | extend_existing32 | 3,445,021 | 3,435,321 | -9,700 | 3,349,535 | 3,349,547 | 12 |
| map / retained | 10,000 | extend_mixed32 | 2,161,543 | 2,151,843 | -9,700 | 2,066,057 | 2,066,069 | 12 |
| map / stable | 10,000 | find_last | 10,219,381 | 10,212,891 | -6,490 | 10,126,604 | 10,126,976 | 372 |
| map / stable | 10,000 | find_middle | 5,697,811 | 5,691,321 | -6,490 | 5,605,034 | 5,605,406 | 372 |
| map / stable | 10,000 | find_miss_full | 10,219,528 | 10,213,038 | -6,490 | 10,126,751 | 10,127,123 | 372 |
| map / stable | 10,000 | fold | 11,039,343 | 11,032,853 | -6,490 | 10,946,566 | 10,946,938 | 372 |
| map / stable | 10,000 | for_each | 10,308,803 | 10,302,313 | -6,490 | 10,216,026 | 10,216,398 | 372 |
| map / retained | 10,000 | get_hit_batch32 | 1,357,545 | 1,351,878 | -5,667 | 1,265,226 | 1,266,065 | 839 |
| map / retained | 10,000 | is_empty | 104,541 | 97,992 | -6,549 | 12,222 | 12,546 | 324 |
| map / stable | 10,000 | is_empty | 185,596 | 178,935 | -6,661 | 92,947 | 93,267 | 320 |
| map / stable | 10,000 | iter_full | 10,429,361 | 10,422,871 | -6,490 | 10,336,584 | 10,336,956 | 372 |
| map / stable | 10,000 | keys_full | 7,381,867 | 7,375,377 | -6,490 | 7,289,090 | 7,289,462 | 372 |
| map / retained | 10,000 | len | 104,539 | 97,990 | -6,549 | 12,220 | 12,544 | 324 |
| map / stable | 10,000 | len | 185,594 | 178,933 | -6,661 | 92,945 | 93,265 | 320 |
| map / retained | 10,000 | new | 258,895 | 249,159 | -9,736 | 161,530 | 161,853 | 323 |
| map / stable | 10,000 | new | 416,670 | 406,806 | -9,864 | 318,861 | 319,164 | 303 |
| map / retained | 10,000 | storage | 103,045 | 96,496 | -6,549 | 10,726 | 11,050 | 324 |
| map / stable | 10,000 | storage | 184,100 | 177,439 | -6,661 | 91,451 | 91,771 | 320 |
| map / stable | 10,000 | try_fold_full | 20,209,709 | 20,203,219 | -6,490 | 20,116,932 | 20,117,304 | 372 |
| map / stable | 10,000 | values_full | 10,378,927 | 10,372,437 | -6,490 | 10,286,150 | 10,286,522 | 372 |
| map / stable | 100,000 | all_true_full | 98,531,146 | 98,524,654 | -6,492 | 98,438,369 | 98,438,739 | 370 |
| map / stable | 100,000 | any_miss_full | 99,431,165 | 99,424,675 | -6,490 | 99,338,388 | 99,338,760 | 372 |
| map / retained | 100,000 | extend_existing32 | 9,073,521 | 9,063,821 | -9,700 | 8,978,035 | 8,978,047 | 12 |
| map / retained | 100,000 | extend_mixed32 | 2,310,850 | 2,301,150 | -9,700 | 2,215,364 | 2,215,376 | 12 |
| map / stable | 100,000 | find_last | 99,331,001 | 99,324,511 | -6,490 | 99,238,224 | 99,238,596 | 372 |
| map / stable | 100,000 | find_middle | 54,177,694 | 54,171,204 | -6,490 | 54,084,917 | 54,085,289 | 372 |
| map / stable | 100,000 | find_miss_full | 99,331,148 | 99,324,658 | -6,490 | 99,238,371 | 99,238,743 | 372 |
| map / stable | 100,000 | fold | 107,530,963 | 107,524,473 | -6,490 | 107,438,186 | 107,438,558 | 372 |
| map / stable | 100,000 | for_each | 100,230,423 | 100,223,933 | -6,490 | 100,137,646 | 100,138,018 | 372 |
| map / retained | 100,000 | get_hit_batch32 | 4,554,765 | 4,549,098 | -5,667 | 4,462,446 | 4,463,285 | 839 |
| map / retained | 100,000 | is_empty | 104,541 | 97,992 | -6,549 | 12,222 | 12,546 | 324 |
| map / stable | 100,000 | is_empty | 185,596 | 178,935 | -6,661 | 92,947 | 93,267 | 320 |
| map / stable | 100,000 | iter_full | 101,430,981 | 101,424,491 | -6,490 | 101,338,204 | 101,338,576 | 372 |
| map / stable | 100,000 | keys_full | 71,031,055 | 71,024,565 | -6,490 | 70,938,278 | 70,938,650 | 372 |
| map / retained | 100,000 | len | 104,539 | 97,990 | -6,549 | 12,220 | 12,544 | 324 |
| map / stable | 100,000 | len | 185,594 | 178,933 | -6,661 | 92,945 | 93,265 | 320 |
| map / retained | 100,000 | new | 258,895 | 249,159 | -9,736 | 161,530 | 161,853 | 323 |
| map / stable | 100,000 | new | 416,670 | 406,806 | -9,864 | 318,861 | 319,164 | 303 |
| map / retained | 100,000 | storage | 103,045 | 96,496 | -6,549 | 10,726 | 11,050 | 324 |
| map / stable | 100,000 | storage | 184,100 | 177,439 | -6,661 | 91,451 | 91,771 | 320 |
| map / stable | 100,000 | try_fold_full | 199,231,329 | 199,224,839 | -6,490 | 199,138,552 | 199,138,924 | 372 |
| map / stable | 100,000 | values_full | 100,930,547 | 100,924,057 | -6,490 | 100,837,770 | 100,838,142 | 372 |
| node-store / retained | 100 | contains-batch | 331,414 | 326,000 | -5,414 | 239,095 | 240,187 | 1,092 |
| node-store / stable | 100 | contains-missing | 206,102 | 199,716 | -6,386 | 113,329 | 113,801 | 472 |
| node-store / stable | 100 | contains-single | 200,728 | 194,236 | -6,492 | 107,951 | 108,321 | 370 |
| node-store / retained | 100 | edit-batch | 1,435,944 | 1,440,217 | 4,273 | 1,340,396 | 1,354,404 | 14,008 |
| node-store / retained | 100 | get-batch | 346,699 | 341,285 | -5,414 | 254,380 | 255,472 | 1,092 |
| node-store / stable | 100 | get-missing | 206,207 | 199,821 | -6,386 | 113,434 | 113,906 | 472 |
| node-store / stable | 100 | get-single | 201,002 | 194,838 | -6,164 | 108,225 | 108,923 | 698 |
| node-store / stable | 100 | ids-full | 344,361 | 337,755 | -6,606 | 251,584 | 251,840 | 256 |
| node-store / stable | 100 | ids-try-next | 342,977 | 336,362 | -6,615 | 250,200 | 250,447 | 247 |
| node-store / retained | 100 | is-empty | 104,453 | 97,900 | -6,553 | 12,134 | 12,454 | 320 |
| node-store / stable | 100 | is-empty | 185,908 | 179,018 | -6,890 | 93,145 | 93,350 | 205 |
| node-store / stable | 100 | iter-from-after-last | 212,081 | 205,829 | -6,252 | 119,304 | 119,914 | 610 |
| node-store / retained | 100 | iter-from-middle | 154,339 | 148,019 | -6,320 | 62,020 | 62,206 | 186 |
| node-store / stable | 100 | iter-from-middle | 245,218 | 238,951 | -6,267 | 152,441 | 153,036 | 595 |
| node-store / retained | 100 | iter-full | 197,796 | 191,967 | -5,829 | 105,477 | 106,154 | 677 |
| node-store / stable | 100 | iter-full | 292,433 | 286,048 | -6,385 | 199,656 | 200,133 | 477 |
| node-store / stable | 100 | iter-ids-full | 344,422 | 337,816 | -6,606 | 251,645 | 251,901 | 256 |
| node-store / retained | 100 | iter-try-next | 196,434 | 190,614 | -5,820 | 104,115 | 104,801 | 686 |
| node-store / stable | 100 | iter-try-next | 291,087 | 284,693 | -6,394 | 198,310 | 198,778 | 468 |
| node-store / stable | 100 | iter-try-next-id | 342,951 | 336,336 | -6,615 | 250,174 | 250,421 | 247 |
| node-store / retained | 100 | len | 104,462 | 97,909 | -6,553 | 12,143 | 12,463 | 320 |
| node-store / stable | 100 | len | 185,917 | 179,027 | -6,890 | 93,154 | 93,359 | 205 |
| node-store / stable | 100 | scan-after-last | 210,916 | 204,858 | -6,058 | 118,139 | 118,943 | 804 |
| node-store / stable | 100 | scan-after-removed | 350,438 | 359,854 | 9,416 | 257,535 | 273,420 | 15,885 |
| node-store / retained | 100 | scan-middle | 243,061 | 240,894 | -2,167 | 150,731 | 155,070 | 4,339 |
| node-store / stable | 100 | scan-pages-256 | 338,150 | 331,535 | -6,615 | 245,373 | 245,620 | 247 |
| node-store / retained | 100 | scan-pages-32 | 270,091 | 263,701 | -6,390 | 177,772 | 177,888 | 116 |
| node-store / retained | 100 | scan-prefix | 234,509 | 231,102 | -3,407 | 142,179 | 145,278 | 3,099 |
| node-store / stable | 100 | scan-prefix | 340,919 | 340,161 | -758 | 247,877 | 253,727 | 5,850 |
| node-store / retained | 100 | scan-zero | 99,836 | 93,283 | -6,553 | 7,517 | 7,837 | 320 |
| node-store / stable | 100 | scan-zero | 181,180 | 174,290 | -6,890 | 88,417 | 88,622 | 205 |
| node-store / retained | 10,000 | contains-batch | 1,719,747 | 1,713,292 | -6,455 | 1,627,184 | 1,627,496 | 312 |
| node-store / retained | 10,000 | contains-missing | 359,505 | 353,659 | -5,846 | 267,186 | 267,602 | 416 |
| node-store / retained | 10,000 | edit-batch | 4,244,772 | 4,241,578 | -3,194 | 4,148,973 | 4,155,498 | 6,525 |
| node-store / retained | 10,000 | get-batch | 1,735,032 | 1,728,577 | -6,455 | 1,642,469 | 1,642,781 | 312 |
| node-store / retained | 10,000 | get-missing | 359,601 | 353,755 | -5,846 | 267,282 | 267,698 | 416 |
| node-store / retained | 10,000 | ids-full | 15,208,194 | 15,202,077 | -6,117 | 15,115,615 | 15,116,020 | 405 |
| node-store / retained | 10,000 | ids-try-next | 15,108,031 | 15,101,795 | -6,236 | 15,015,452 | 15,015,738 | 286 |
| node-store / retained | 10,000 | is-empty | 105,197 | 98,392 | -6,805 | 12,618 | 12,705 | 87 |
| node-store / stable | 10,000 | is-empty | 186,312 | 179,721 | -6,591 | 93,394 | 93,695 | 301 |
| node-store / retained | 10,000 | iter-full | 9,960,796 | 9,954,679 | -6,117 | 9,868,217 | 9,868,622 | 405 |
| node-store / retained | 10,000 | iter-ids-full | 15,208,255 | 15,202,138 | -6,117 | 15,115,676 | 15,116,081 | 405 |
| node-store / retained | 10,000 | iter-try-next | 9,860,892 | 9,854,439 | -6,453 | 9,768,313 | 9,768,382 | 69 |
| node-store / retained | 10,000 | iter-try-next-id | 15,108,005 | 15,101,769 | -6,236 | 15,015,426 | 15,015,712 | 286 |
| node-store / retained | 10,000 | len | 105,206 | 98,401 | -6,805 | 12,627 | 12,714 | 87 |
| node-store / stable | 10,000 | len | 186,321 | 179,730 | -6,591 | 93,403 | 93,704 | 301 |
| node-store / retained | 10,000 | scan-after-removed | 575,271 | 583,758 | 8,487 | 482,822 | 497,804 | 14,982 |
| node-store / retained | 10,000 | scan-middle | 490,676 | 496,491 | 5,815 | 398,097 | 410,548 | 12,451 |
| node-store / stable | 10,000 | scan-pages-256 | 16,138,202 | 16,218,969 | 80,767 | 16,045,166 | 16,132,531 | 87,365 |
| node-store / retained | 10,000 | scan-pages-32 | 17,760,320 | 17,773,586 | 13,266 | 17,667,741 | 17,687,529 | 19,788 |
| node-store / retained | 10,000 | scan-prefix | 323,579 | 317,824 | -5,755 | 231,000 | 231,881 | 881 |
| node-store / retained | 10,000 | scan-zero | 100,580 | 93,775 | -6,805 | 8,001 | 8,088 | 87 |
| node-store / stable | 10,000 | scan-zero | 181,695 | 174,999 | -6,696 | 88,777 | 88,958 | 181 |
| node-store / retained | 100,000 | contains-batch | 4,524,282 | 4,519,294 | -4,988 | 4,431,967 | 4,433,231 | 1,264 |
| node-store / retained | 100,000 | contains-missing | 277,125 | 271,027 | -6,098 | 184,800 | 184,970 | 170 |
| node-store / retained | 100,000 | edit-batch | 12,325,785 | 12,326,611 | 826 | 12,230,016 | 12,240,527 | 10,511 |
| node-store / retained | 100,000 | get-batch | 6,539,567 | 6,534,579 | -4,988 | 6,447,252 | 6,448,516 | 1,264 |
| node-store / retained | 100,000 | get-missing | 277,239 | 271,132 | -6,107 | 184,914 | 185,075 | 161 |
| node-store / retained | 100,000 | is-empty | 105,168 | 98,376 | -6,792 | 12,609 | 12,686 | 77 |
| node-store / stable | 100,000 | is-empty | 186,423 | 179,514 | -6,909 | 93,505 | 93,592 | 87 |
| node-store / retained | 100,000 | iter-from-middle | 471,053 | 465,055 | -5,998 | 378,494 | 379,005 | 511 |
| node-store / stable | 100,000 | iter-full | 101,739,534 | 101,733,319 | -6,215 | 101,646,498 | 101,646,900 | 402 |
| node-store / retained | 100,000 | iter-try-next | 96,297,113 | 96,290,799 | -6,314 | 96,204,554 | 96,204,749 | 195 |
| node-store / retained | 100,000 | len | 105,177 | 98,385 | -6,792 | 12,618 | 12,695 | 77 |
| node-store / stable | 100,000 | len | 186,432 | 179,523 | -6,909 | 93,514 | 93,601 | 87 |
| node-store / retained | 100,000 | scan-middle | 567,148 | 568,345 | 1,197 | 474,817 | 482,520 | 7,703 |
| node-store / retained | 100,000 | scan-pages-256 | 132,730,352 | 133,658,256 | 927,904 | 132,637,793 | 133,572,206 | 934,413 |
| node-store / stable | 100,000 | scan-pages-256 | 158,258,717 | 158,943,755 | 685,038 | 158,165,681 | 158,857,336 | 691,655 |
| node-store / retained | 100,000 | scan-pages-32 | 174,333,589 | 176,042,628 | 1,709,039 | 174,241,030 | 175,956,578 | 1,715,548 |
| node-store / retained | 100,000 | scan-zero | 100,551 | 93,759 | -6,792 | 7,992 | 8,069 | 77 |
| node-store / stable | 100,000 | scan-zero | 181,695 | 174,786 | -6,909 | 88,777 | 88,864 | 87 |
| rtree / retained | 100 | insert-batch | 1,893,564 | 1,900,033 | 6,469 | 1,797,036 | 1,814,168 | 17,132 |
| rtree / stable | 100 | insert-batch | 1,911,894 | 1,915,230 | 3,336 | 1,814,933 | 1,829,029 | 14,096 |
| rtree / stable | 100 | insert-single | 381,865 | 372,055 | -9,810 | 285,813 | 285,851 | 38 |
| rtree / retained | 100 | is-empty | 104,379 | 97,826 | -6,553 | 12,060 | 12,380 | 320 |
| rtree / stable | 100 | is-empty | 185,434 | 178,769 | -6,665 | 92,785 | 93,101 | 316 |
| rtree / retained | 100 | len | 104,385 | 97,832 | -6,553 | 12,066 | 12,386 | 320 |
| rtree / stable | 100 | len | 185,440 | 178,775 | -6,665 | 92,791 | 93,107 | 316 |
| rtree / retained | 100 | populate | 3,786,735 | 3,801,277 | 14,542 | 3,690,547 | 3,714,803 | 24,256 |
| rtree / stable | 100 | populate | 4,013,380 | 4,024,209 | 10,829 | 3,916,754 | 3,937,415 | 20,661 |
| rtree / retained | 100 | remove-batch | 1,552,139 | 1,558,133 | 5,994 | 1,455,622 | 1,471,328 | 15,706 |
| rtree / stable | 100 | remove-batch | 1,762,142 | 1,761,696 | -446 | 1,665,181 | 1,674,669 | 9,488 |
| rtree / stable | 100 | search-boundary | 207,725 | 201,847 | -5,878 | 114,931 | 115,667 | 736 |
| rtree / stable | 100 | search-page-node-budget | 194,421 | 188,211 | -6,210 | 101,627 | 102,031 | 404 |
| rtree / retained | 100 | search-pages-budget-1 | 390,217 | 391,531 | 1,314 | 297,062 | 304,882 | 7,820 |
| rtree / stable | 100 | search-pages-budget-1 | 486,475 | 492,983 | 6,508 | 392,845 | 405,967 | 13,122 |
| rtree / retained | 100 | search-pages-budget-128 | 341,527 | 342,311 | 784 | 248,372 | 255,538 | 7,166 |
| rtree / stable | 100 | search-pages-budget-128 | 439,262 | 444,575 | 5,313 | 345,632 | 357,435 | 11,803 |
| rtree / retained | 100 | search-pages-budget-8 | 329,843 | 329,897 | 54 | 236,688 | 243,248 | 6,560 |
| rtree / stable | 100 | search-pages-budget-8 | 425,836 | 431,084 | 5,248 | 332,206 | 344,068 | 11,862 |
| rtree / retained | 100 | search-pages-result-1 | 898,943 | 908,158 | 9,215 | 805,788 | 821,509 | 15,721 |
| rtree / retained | 100 | search-pages-result-256 | 316,737 | 316,654 | -83 | 223,458 | 229,881 | 6,423 |
| rtree / stable | 100 | search-pages-result-256 | 413,101 | 418,232 | 5,131 | 319,347 | 331,092 | 11,745 |
| rtree / stable | 100 | search-point-hit | 212,870 | 206,745 | -6,125 | 120,076 | 120,565 | 489 |
| rtree / stable | 100 | search-point-miss | 193,139 | 186,925 | -6,214 | 100,345 | 100,745 | 400 |
| rtree / stable | 100 | search-window | 267,893 | 263,252 | -4,641 | 175,244 | 177,206 | 1,962 |
| rtree / retained | 10,000 | insert-batch | 3,898,737 | 3,897,843 | -894 | 3,802,334 | 3,811,152 | 8,818 |
| rtree / stable | 10,000 | insert-duplicate | 1,144,563 | 1,135,528 | -9,035 | 1,048,511 | 1,049,410 | 899 |
| rtree / stable | 10,000 | insert-single | 1,139,831 | 1,130,136 | -9,695 | 1,043,779 | 1,044,018 | 239 |
| rtree / retained | 10,000 | is-empty | 104,499 | 97,946 | -6,553 | 12,180 | 12,500 | 320 |
| rtree / stable | 10,000 | is-empty | 185,554 | 178,889 | -6,665 | 92,905 | 93,221 | 316 |
| rtree / retained | 10,000 | len | 104,505 | 97,952 | -6,553 | 12,186 | 12,506 | 320 |
| rtree / stable | 10,000 | len | 185,560 | 178,895 | -6,665 | 92,911 | 93,227 | 316 |
| rtree / retained | 10,000 | populate | 934,485,780 | 939,085,722 | 4,599,942 | 932,440,409 | 937,240,154 | 4,799,745 |
| rtree / stable | 10,000 | populate | 946,809,666 | 956,897,256 | 10,087,590 | 944,755,893 | 955,040,096 | 10,284,203 |
| rtree / stable | 10,000 | remove-batch | 8,262,218 | 8,282,748 | 20,530 | 8,159,592 | 8,189,376 | 29,784 |
| rtree / retained | 10,000 | search-boundary | 864,716 | 862,986 | -1,730 | 771,565 | 776,341 | 4,776 |
| rtree / retained | 10,000 | search-pages-budget-1 | 54,038,228 | 54,540,701 | 502,473 | 53,938,921 | 54,447,546 | 508,625 |
| rtree / stable | 10,000 | search-pages-budget-1 | 55,432,332 | 57,751,290 | 2,318,958 | 55,332,815 | 57,657,764 | 2,324,949 |
| rtree / retained | 10,000 | search-pages-budget-128 | 47,370,906 | 48,017,601 | 646,695 | 47,271,971 | 47,924,047 | 652,076 |
| rtree / stable | 10,000 | search-pages-budget-128 | 48,896,264 | 50,718,773 | 1,822,509 | 48,797,148 | 50,625,595 | 1,828,447 |
| rtree / retained | 10,000 | search-pages-budget-8 | 47,597,622 | 47,938,427 | 340,805 | 47,497,801 | 47,845,262 | 347,461 |
| rtree / stable | 10,000 | search-pages-budget-8 | 48,991,726 | 50,536,652 | 1,544,926 | 48,891,695 | 50,442,996 | 1,551,301 |
| rtree / retained | 10,000 | search-pages-result-1 | 100,363,277 | 101,416,126 | 1,052,849 | 100,263,970 | 101,322,971 | 1,059,001 |
| rtree / stable | 10,000 | search-pages-result-1 | 105,907,634 | 107,267,994 | 1,360,360 | 105,808,117 | 107,174,468 | 1,366,351 |
| rtree / retained | 10,000 | search-pages-result-256 | 45,224,704 | 45,766,410 | 541,706 | 45,124,335 | 45,672,619 | 548,284 |
| rtree / stable | 10,000 | search-pages-result-256 | 46,634,382 | 48,544,952 | 1,910,570 | 46,533,822 | 48,450,907 | 1,917,085 |
| rtree / retained | 10,000 | search-point-hit | 959,150 | 958,535 | -615 | 865,999 | 871,890 | 5,891 |
| rtree / retained | 10,000 | search-window | 983,118 | 981,658 | -1,460 | 889,702 | 894,748 | 5,046 |
| rtree / retained | 100,000 | insert-batch | 4,464,230 | 4,479,921 | 15,691 | 4,367,931 | 4,393,334 | 25,403 |
| rtree / stable | 100,000 | insert-batch | 4,690,134 | 4,694,705 | 4,571 | 4,593,367 | 4,607,636 | 14,269 |
| rtree / retained | 100,000 | is-empty | 104,499 | 97,946 | -6,553 | 12,180 | 12,500 | 320 |
| rtree / stable | 100,000 | is-empty | 185,554 | 178,889 | -6,665 | 92,905 | 93,221 | 316 |
| rtree / retained | 100,000 | len | 104,505 | 97,952 | -6,553 | 12,186 | 12,506 | 320 |
| rtree / stable | 100,000 | len | 185,560 | 178,895 | -6,665 | 92,911 | 93,227 | 316 |
| rtree / retained | 100,000 | populate | 14,832,896,198 | 14,962,033,146 | 129,136,948 | 14,812,853,356 | 14,943,905,298 | 131,051,942 |
| rtree / stable | 100,000 | populate | 14,935,059,947 | 15,195,487,928 | 260,427,981 | 14,914,911,918 | 15,177,241,780 | 262,329,862 |
| rtree / retained | 100,000 | remove-batch | 27,447,579 | 27,553,794 | 106,215 | 27,345,180 | 27,459,825 | 114,645 |
| rtree / retained | 100,000 | remove-budget-4096 | 2,921,900 | 2,927,074 | 5,174 | 2,825,180 | 2,839,958 | 14,778 |
| rtree / retained | 100,000 | remove-budget-65536 | 2,921,900 | 2,927,074 | 5,174 | 2,825,180 | 2,839,958 | 14,778 |
| rtree / retained | 100,000 | remove-single | 2,920,960 | 2,925,225 | 4,265 | 2,824,385 | 2,838,362 | 13,977 |
| rtree / retained | 100,000 | search-boundary | 868,386 | 866,158 | -2,228 | 775,121 | 779,399 | 4,278 |
| rtree / retained | 100,000 | search-page-node-budget | 191,524 | 185,021 | -6,503 | 99,209 | 99,212 | 3 |
| rtree / retained | 100,000 | search-pages-budget-1 | 525,370,674 | 549,781,479 | 24,410,805 | 525,271,683 | 549,688,791 | 24,417,108 |
| rtree / stable | 100,000 | search-pages-budget-1 | 538,868,277 | 583,402,951 | 44,534,674 | 538,769,095 | 583,309,892 | 44,540,797 |
| rtree / retained | 100,000 | search-pages-budget-128 | 458,003,426 | 484,064,220 | 26,060,794 | 457,904,011 | 483,970,932 | 26,066,921 |
| rtree / stable | 100,000 | search-pages-budget-128 | 472,794,261 | 512,495,941 | 39,701,680 | 472,694,636 | 512,402,556 | 39,707,920 |
| rtree / retained | 100,000 | search-pages-budget-8 | 458,964,697 | 486,098,569 | 27,133,872 | 458,865,681 | 486,005,261 | 27,139,580 |
| rtree / stable | 100,000 | search-pages-budget-8 | 472,462,298 | 511,348,911 | 38,886,613 | 472,363,093 | 511,255,774 | 38,892,681 |
| rtree / retained | 100,000 | search-pages-result-1 | 961,431,596 | 988,241,759 | 26,810,163 | 961,332,605 | 988,149,071 | 26,816,466 |
| rtree / stable | 100,000 | search-pages-result-1 | 1,016,452,352 | 1,051,392,388 | 34,940,036 | 1,016,353,170 | 1,051,299,329 | 34,946,159 |
| rtree / retained | 100,000 | search-pages-result-256 | 437,007,821 | 462,714,413 | 25,706,592 | 436,908,211 | 462,620,686 | 25,712,475 |
| rtree / stable | 100,000 | search-pages-result-256 | 450,668,918 | 489,241,614 | 38,572,696 | 450,569,098 | 489,147,216 | 38,578,118 |
| rtree / retained | 100,000 | search-point-hit | 2,347,712 | 2,348,984 | 1,272 | 2,254,217 | 2,262,167 | 7,950 |
| rtree / retained | 100,000 | search-window | 1,085,720 | 1,084,349 | -1,371 | 992,583 | 997,718 | 5,135 |
| set / stable | 100 | all-false-first | 209,355 | 202,861 | -6,494 | 116,578 | 116,946 | 368 |
| set / stable | 100 | all-true-full | 264,896 | 258,402 | -6,494 | 172,119 | 172,487 | 368 |
| set / stable | 100 | any-first | 209,337 | 202,843 | -6,494 | 116,560 | 116,928 | 368 |
| set / stable | 100 | any-miss | 264,876 | 258,382 | -6,494 | 172,099 | 172,467 | 368 |
| set / retained | 100 | contains-hit-32 | 309,403 | 303,996 | -5,407 | 217,084 | 218,183 | 1,099 |
| set / retained | 100 | contains-miss-32 | 397,639 | 392,232 | -5,407 | 305,320 | 306,419 | 1,099 |
| set / stable | 100 | find-first | 209,303 | 202,809 | -6,494 | 116,526 | 116,894 | 368 |
| set / stable | 100 | find-last | 264,557 | 258,063 | -6,494 | 171,780 | 172,148 | 368 |
| set / stable | 100 | find-miss | 264,645 | 258,151 | -6,494 | 171,868 | 172,236 | 368 |
| set / stable | 100 | first | 209,704 | 203,210 | -6,494 | 116,927 | 117,295 | 368 |
| set / stable | 100 | fold-full | 263,880 | 257,386 | -6,494 | 171,103 | 171,471 | 368 |
| set / stable | 100 | for-each-full | 264,571 | 258,077 | -6,494 | 171,794 | 172,162 | 368 |
| set / retained | 100 | get-hit-32 | 308,770 | 303,805 | -4,965 | 216,451 | 217,992 | 1,541 |
| set / retained | 100 | get-miss-32 | 396,590 | 391,625 | -4,965 | 304,271 | 305,812 | 1,541 |
| set / retained | 100 | is-empty | 104,401 | 97,848 | -6,553 | 12,082 | 12,402 | 320 |
| set / stable | 100 | is-empty | 185,456 | 178,791 | -6,665 | 92,807 | 93,123 | 316 |
| set / stable | 100 | iter-from-75pct-32 | 220,901 | 214,407 | -6,494 | 128,124 | 128,492 | 368 |
| set / stable | 100 | iter-full | 265,757 | 259,263 | -6,494 | 172,980 | 173,348 | 368 |
| set / stable | 100 | iter-prefix-32 | 224,029 | 217,535 | -6,494 | 131,252 | 131,620 | 368 |
| set / retained | 100 | iter-reverse-from-75pct-32 | 140,916 | 134,447 | -6,469 | 48,597 | 48,634 | 37 |
| set / stable | 100 | iter-reverse-from-75pct-32 | 231,455 | 225,034 | -6,421 | 138,678 | 139,119 | 441 |
| set / retained | 100 | len | 104,410 | 97,857 | -6,553 | 12,091 | 12,411 | 320 |
| set / stable | 100 | len | 185,465 | 178,800 | -6,665 | 92,816 | 93,132 | 316 |
| set / retained | 100 | new-empty | 271,028 | 261,525 | -9,503 | 173,657 | 174,250 | 593 |
| set / stable | 100 | new-empty | 425,782 | 416,139 | -9,643 | 328,081 | 328,642 | 561 |
| set / stable | 100 | range-empty | 209,352 | 202,858 | -6,494 | 116,575 | 116,943 | 368 |
| set / stable | 100 | range-middle-32 | 236,699 | 230,205 | -6,494 | 143,922 | 144,290 | 368 |
| set / stable | 100 | range-reverse-middle-32 | 242,790 | 236,082 | -6,708 | 150,013 | 150,167 | 154 |
| set / stable | 100 | read-page-middle-32 | 236,274 | 229,780 | -6,494 | 143,497 | 143,865 | 368 |
| set / stable | 100 | read-page-reverse-middle-32 | 243,024 | 236,316 | -6,708 | 150,247 | 150,401 | 154 |
| set / retained | 100 | read-page-zero | 99,654 | 93,101 | -6,553 | 7,335 | 7,655 | 320 |
| set / stable | 100 | read-page-zero | 180,709 | 174,044 | -6,665 | 88,060 | 88,376 | 316 |
| set / retained | 100 | remove-miss-32 | 716,545 | 708,989 | -7,556 | 621,090 | 623,246 | 2,156 |
| set / stable | 100 | remove-miss-32 | 1,027,175 | 1,017,497 | -9,678 | 931,262 | 931,404 | 142 |
| set / retained | 100 | take-miss-32 | 716,723 | 708,335 | -8,388 | 621,268 | 622,592 | 1,324 |
| set / stable | 100 | try-fold-full | 341,833 | 335,339 | -6,494 | 249,056 | 249,424 | 368 |
| set / stable | 100 | try-next-prefix-32 | 223,226 | 216,732 | -6,494 | 130,449 | 130,817 | 368 |
| set / stable | 100 | try-next-reverse-prefix-32 | 225,661 | 219,192 | -6,469 | 132,884 | 133,277 | 393 |
| set / stable | 10,000 | all-true-full | 7,136,128 | 7,129,634 | -6,494 | 7,043,351 | 7,043,719 | 368 |
| set / stable | 10,000 | any-miss | 7,136,108 | 7,129,614 | -6,494 | 7,043,331 | 7,043,699 | 368 |
| set / retained | 10,000 | contains-hit-32 | 508,192 | 502,657 | -5,535 | 415,991 | 416,962 | 971 |
| set / retained | 10,000 | contains-miss-32 | 785,586 | 780,051 | -5,535 | 693,385 | 694,356 | 971 |
| set / stable | 10,000 | find-last | 7,115,989 | 7,109,495 | -6,494 | 7,023,212 | 7,023,580 | 368 |
| set / stable | 10,000 | find-miss | 7,116,077 | 7,109,583 | -6,494 | 7,023,300 | 7,023,668 | 368 |
| set / stable | 10,000 | fold-full | 7,105,292 | 7,098,798 | -6,494 | 7,012,515 | 7,012,883 | 368 |
| set / stable | 10,000 | for-each-full | 7,165,383 | 7,158,889 | -6,494 | 7,072,606 | 7,072,974 | 368 |
| set / retained | 10,000 | get-hit-32 | 507,815 | 502,850 | -4,965 | 415,614 | 417,155 | 1,541 |
| set / retained | 10,000 | get-miss-32 | 784,793 | 779,828 | -4,965 | 692,592 | 694,133 | 1,541 |
| set / retained | 10,000 | is-empty | 104,521 | 97,968 | -6,553 | 12,202 | 12,522 | 320 |
| set / stable | 10,000 | is-empty | 185,576 | 178,911 | -6,665 | 92,927 | 93,243 | 316 |
| set / stable | 10,000 | iter-full | 7,225,969 | 7,219,475 | -6,494 | 7,133,192 | 7,133,560 | 368 |
| set / retained | 10,000 | len | 104,530 | 97,977 | -6,553 | 12,211 | 12,531 | 320 |
| set / stable | 10,000 | len | 185,585 | 178,920 | -6,665 | 92,936 | 93,252 | 316 |
| set / retained | 10,000 | new-empty | 271,028 | 261,525 | -9,503 | 173,657 | 174,250 | 593 |
| set / stable | 10,000 | new-empty | 426,003 | 416,360 | -9,643 | 328,201 | 328,762 | 561 |
| set / retained | 10,000 | read-page-zero | 99,654 | 93,101 | -6,553 | 7,335 | 7,655 | 320 |
| set / stable | 10,000 | read-page-zero | 180,709 | 174,044 | -6,665 | 88,060 | 88,376 | 316 |
| set / retained | 10,000 | remove-miss-32 | 1,250,910 | 1,243,514 | -7,396 | 1,155,569 | 1,157,885 | 2,316 |
| set / stable | 10,000 | remove-miss-32 | 1,673,156 | 1,663,627 | -9,529 | 1,577,357 | 1,577,648 | 291 |
| set / retained | 10,000 | take-miss-32 | 1,251,120 | 1,242,892 | -8,228 | 1,155,779 | 1,157,263 | 1,484 |
| set / stable | 10,000 | try-fold-full | 14,855,745 | 14,849,251 | -6,494 | 14,762,968 | 14,763,336 | 368 |
| set / stable | 100,000 | all-true-full | 69,154,928 | 69,148,434 | -6,494 | 69,062,151 | 69,062,519 | 368 |
| set / stable | 100,000 | any-miss | 69,154,908 | 69,148,414 | -6,494 | 69,062,131 | 69,062,499 | 368 |
| set / retained | 100,000 | contains-hit-32 | 553,134 | 547,599 | -5,535 | 460,933 | 461,904 | 971 |
| set / retained | 100,000 | contains-miss-32 | 779,154 | 773,619 | -5,535 | 686,953 | 687,924 | 971 |
| set / stable | 100,000 | find-last | 68,954,789 | 68,948,295 | -6,494 | 68,862,012 | 68,862,380 | 368 |
| set / stable | 100,000 | find-miss | 68,954,877 | 68,948,383 | -6,494 | 68,862,100 | 68,862,468 | 368 |
| set / stable | 100,000 | fold-full | 68,854,092 | 68,847,598 | -6,494 | 68,761,315 | 68,761,683 | 368 |
| set / stable | 100,000 | for-each-full | 69,454,183 | 69,447,689 | -6,494 | 69,361,406 | 69,361,774 | 368 |
| set / retained | 100,000 | get-hit-32 | 552,757 | 547,792 | -4,965 | 460,556 | 462,097 | 1,541 |
| set / retained | 100,000 | get-miss-32 | 778,361 | 773,396 | -4,965 | 686,160 | 687,701 | 1,541 |
| set / retained | 100,000 | is-empty | 104,521 | 97,968 | -6,553 | 12,202 | 12,522 | 320 |
| set / stable | 100,000 | is-empty | 185,576 | 178,911 | -6,665 | 92,927 | 93,243 | 316 |
| set / stable | 100,000 | iter-full | 70,054,769 | 70,048,275 | -6,494 | 69,961,992 | 69,962,360 | 368 |
| set / retained | 100,000 | len | 104,530 | 97,977 | -6,553 | 12,211 | 12,531 | 320 |
| set / stable | 100,000 | len | 185,585 | 178,920 | -6,665 | 92,936 | 93,252 | 316 |
| set / retained | 100,000 | new-empty | 271,028 | 261,525 | -9,503 | 173,657 | 174,250 | 593 |
| set / stable | 100,000 | new-empty | 426,003 | 416,360 | -9,643 | 328,201 | 328,762 | 561 |
| set / retained | 100,000 | read-page-zero | 99,654 | 93,101 | -6,553 | 7,335 | 7,655 | 320 |
| set / stable | 100,000 | read-page-zero | 180,709 | 174,044 | -6,665 | 88,060 | 88,376 | 316 |
| set / retained | 100,000 | remove-miss-32 | 1,230,206 | 1,222,810 | -7,396 | 1,134,865 | 1,137,181 | 2,316 |
| set / stable | 100,000 | remove-miss-32 | 1,652,452 | 1,642,923 | -9,529 | 1,556,653 | 1,556,944 | 291 |
| set / retained | 100,000 | take-miss-32 | 1,230,416 | 1,222,188 | -8,228 | 1,135,075 | 1,136,559 | 1,484 |
| set / stable | 100,000 | try-fold-full | 146,354,545 | 146,348,051 | -6,494 | 146,261,768 | 146,262,136 | 368 |

## All point regressions in either body or inner

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / stable | 100,000 | predicate-find-last | 99,030,222 | 99,023,976 | -6,246 | 98,937,652 | 98,938,020 | 368 |
| map / stable | 100,000 | predicate-find-middle | 54,026,912 | 54,020,666 | -6,246 | 53,934,342 | 53,934,710 | 368 |
| map / stable | 100,000 | predicate-find-miss | 99,030,358 | 99,024,112 | -6,246 | 98,937,788 | 98,938,156 | 368 |

## Population memory

Old → combined committed measurements. Store allocations overlap IC capacity; do not sum them. These are not temporary peaks or dirty-page counts.

| Collection / placement | Size | Allocated Store blocks | Allocated Store bytes | Wasm capacity bytes | Stable capacity bytes |
|---|---:|---:|---:|---:|---:|
| append-log / retained | 100 | 17 → 17 | 24,320 → 24,320 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| append-log / retained | 10,000 | 40 → 40 | 118,528 → 118,528 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| append-log / retained | 100,000 | 247 → 247 | 966,400 → 966,400 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| append-log / stable | 100 | 17 → 17 | 24,320 → 24,320 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| append-log / stable | 10,000 | 40 → 40 | 118,528 → 118,528 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| append-log / stable | 100,000 | 247 → 247 | 966,400 → 966,400 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| blob / retained | 100 | 16 → 16 | 38,144 → 38,144 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| blob / retained | 10,000 | 16 → 16 | 38,144 → 38,144 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| blob / retained | 100,000 | 22 → 22 | 136,448 → 136,448 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| blob / stable | 100 | 16 → 16 | 38,144 → 38,144 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| blob / stable | 10,000 | 16 → 16 | 38,144 → 38,144 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| blob / stable | 100,000 | 22 → 22 | 136,448 → 136,448 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| cell / retained | 100 | 13 → 13 | 19,456 → 19,456 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| cell / retained | 10,000 | 13 → 13 | 51,968 → 51,968 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| cell / retained | 100,000 | 13 → 13 | 281,344 → 281,344 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| cell / stable | 100 | 13 → 13 | 19,456 → 19,456 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| cell / stable | 10,000 | 13 → 13 | 51,968 → 51,968 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| cell / stable | 100,000 | 13 → 13 | 281,344 → 281,344 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| deque / retained | 100 | 17 → 17 | 24,320 → 24,320 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| deque / retained | 10,000 | 40 → 40 | 118,528 → 118,528 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| deque / retained | 100,000 | 247 → 247 | 966,400 → 966,400 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| deque / stable | 100 | 17 → 17 | 24,320 → 24,320 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| deque / stable | 10,000 | 40 → 40 | 118,528 → 118,528 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| deque / stable | 100,000 | 247 → 247 | 966,400 → 966,400 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| history-ring / retained | 100 | 17 → 17 | 24,320 → 24,320 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| history-ring / retained | 10,000 | 40 → 40 | 118,528 → 118,528 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| history-ring / retained | 100,000 | 247 → 247 | 966,400 → 966,400 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| history-ring / stable | 100 | 17 → 17 | 24,320 → 24,320 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| history-ring / stable | 10,000 | 40 → 40 | 118,528 → 118,528 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| history-ring / stable | 100,000 | 247 → 247 | 966,400 → 966,400 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| map / retained | 100 | 27 → 27 | 32,000 → 32,000 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| map / retained | 10,000 | 937 → 937 | 750,848 → 750,848 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| map / retained | 100,000 | 9,025 → 9,025 | 7,108,864 → 7,108,864 | 24,444,928 → 24,444,928 | 65,536 → 65,536 |
| map / stable | 100 | 27 → 27 | 32,000 → 32,000 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| map / stable | 10,000 | 937 → 937 | 750,848 → 750,848 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| map / stable | 100,000 | 9,025 → 9,025 | 7,108,864 → 7,108,864 | 18,153,472 → 18,153,472 | 7,667,712 → 7,667,712 |
| node-store / retained | 100 | 31 → 31 | 34,048 → 34,048 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| node-store / retained | 10,000 | 1,276 → 1,276 | 1,020,160 → 1,020,160 | 19,202,048 → 19,202,048 | 65,536 → 65,536 |
| node-store / retained | 100,000 | 12,613 → 12,613 | 10,016,512 → 10,016,512 | 27,590,656 → 27,590,656 | 65,536 → 65,536 |
| node-store / stable | 100 | 31 → 31 | 34,048 → 34,048 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| node-store / stable | 10,000 | 1,276 → 1,276 | 1,020,160 → 1,020,160 | 18,153,472 → 18,153,472 | 2,424,832 → 2,424,832 |
| node-store / stable | 100,000 | 12,613 → 12,613 | 10,016,512 → 10,016,512 | 18,153,472 → 18,153,472 | 10,813,440 → 10,813,440 |
| rtree / retained | 100 | 32 → 32 | 28,928 → 28,928 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| rtree / retained | 10,000 | 2,134 → 2,134 | 1,105,152 → 1,105,152 | 19,202,048 → 19,202,048 | 65,536 → 65,536 |
| rtree / retained | 100,000 | 21,163 → 21,163 | 10,848,000 → 10,848,000 | 28,639,232 → 28,639,232 | 65,536 → 65,536 |
| rtree / stable | 100 | 32 → 32 | 28,928 → 28,928 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| rtree / stable | 10,000 | 2,134 → 2,134 | 1,105,152 → 1,105,152 | 18,153,472 → 18,153,472 | 2,424,832 → 2,424,832 |
| rtree / stable | 100,000 | 21,163 → 21,163 | 10,848,000 → 10,848,000 | 18,153,472 → 18,153,472 | 11,862,016 → 11,862,016 |
| set / retained | 100 | 23 → 23 | 29,696 → 29,696 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| set / retained | 10,000 | 459 → 459 | 491,520 → 491,520 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| set / retained | 100,000 | 4,497 → 4,497 | 4,746,240 → 4,746,240 | 22,347,776 → 22,347,776 | 65,536 → 65,536 |
| set / stable | 100 | 23 → 23 | 29,696 → 29,696 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| set / stable | 10,000 | 459 → 459 | 491,520 → 491,520 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| set / stable | 100,000 | 4,497 → 4,497 | 4,746,240 → 4,746,240 | 18,153,472 → 18,153,472 | 5,570,560 → 5,570,560 |

All common population counters are in [population-memory-comparison.csv](../../artifacts/2026-10-17-optimized-store/comparison/population-memory-comparison.csv); unavailable counters remain unavailable.

## Standalone experiments and qualification

Dispositions are supplied by the measurement owner and explained in [the round decision record](../../../experiments/2026-10-17-collection-notes/2026-10-17-optimization-round.md). Standalone gains are not summed to predict the combined result.

| Disposition | Experiment evidence |
|---|---|
| accepted | [allocator-handoff](../../artifacts/2026-10-17-performance-candidates/allocator-handoff/report.md) |
| accepted | [cached-store](../../artifacts/2026-10-17-performance-candidates/cached-store/report.md) |
| accepted | [cached-store-admission](../../artifacts/2026-10-17-performance-candidates/cached-store-admission/report.md) |
| accepted | [prefix-clear](../../artifacts/2026-10-17-performance-candidates/prefix-clear/report.md) |
| accepted | [packed-branches](../../artifacts/2026-10-17-performance-candidates/packed-branches/report.md) |
| accepted | [sequence-header](../../artifacts/2026-10-17-performance-candidates/sequence-header/report.md) |
| accepted-stable-only-revision | [stable-only](../../../experiments/2026-10-17-metadata/stable-only/README.md) |
| rejected | [pooled-leaves](../../artifacts/2026-10-17-performance-candidates/pooled-leaves/report.md) |
| rejected-original-all-backing | [fused-read](../../artifacts/2026-10-17-performance-candidates/fused-read/report.md) |
| rejected-no-Actor | [no-actor](../../artifacts/2026-10-17-performance-candidates/no-actor/report.md) |

Qualification evidence:

- [native](../../artifacts/2026-10-17-optimized-store/qualification/native-summary.json)
- [ic](../../artifacts/2026-10-17-optimized-store/qualification/ic-report.json)
- [apps](../../artifacts/2026-10-17-optimized-store/qualification/apps-report.json)
- [execution](../../artifacts/2026-10-17-optimized-store/qualification/execution-provenance.json)
- [summary](../../artifacts/2026-10-17-optimized-store/qualification.md)

## Exact inputs

Editorial correction, 17 October 2026: the full-report and qualification-summary
hashes below were refreshed after changing “both stores” to “both backings” in
those prose documents. Their measurements and all raw result, source, Wasm and
execution-receipt hashes are unchanged.

- [api.json](../results/2026-10-16-234007/merged/api.json) — `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`
- [api.json](../results/2026-10-17-005041/merged/api.json) — `3728d40d1ebe26763e3862278e0d406470abe1530689836ec342c056bed256bc`
- [api-comparison.json](../../artifacts/2026-10-17-optimized-store/comparison/api-comparison.json) — `2007d404f2223bbb4e36acd79a432a9c7736ed85b750621846cde1b2f347e3ce`
- [api-comparison.csv](../../artifacts/2026-10-17-optimized-store/comparison/api-comparison.csv) — `64e52f10f67f07474753a5058a2506f7e29f1be3fac131289db8113ef466e19a`
- [population-memory-comparison.csv](../../artifacts/2026-10-17-optimized-store/comparison/population-memory-comparison.csv) — `1d1e8f1d7acf758dc5b285123c065afce80a6dffbbf05d0ba6c1efd6dfe3ade5`
- [points-comparison.json](../../artifacts/2026-10-17-optimized-store/points-comparison.json) — `e971e3547eb7f513589276376f9f6ec119093df90c122a2dcdf5894ecb646cea`
- [bench-2026-10-17-005041.md](bench-2026-10-17-005041.md) — `7df7d25cc348d5250bef49998164a02c8e96237b37ad8ba392cfc8a8d19b988e`
- [2026-10-17-optimization-round.md](../../../experiments/2026-10-17-collection-notes/2026-10-17-optimization-round.md) — `eda62db80d636ad085a72142b113da689dd90161db808e73d8b2b7385d3fd808`
- [test-only-refreeze.json](../../artifacts/2026-10-17-optimized-store/test-only-refreeze.json) — `66c499c2e15e75bbbd008a43d41ee11c2249a5845d0980572c1f173760e04095`
- [upstream-comparison.md](../../artifacts/2026-10-17-optimized-store/upstream-comparison.md) — `94e3b41549baabae7ad61087157fa3724a2ffa41a4e8286d579c4b03f4833793`
- [results.json](../../artifacts/2026-10-16-compact-private-access/points-candidate/new-retained/results.json) — `981d51e763e661c8ec420162c77b81a5022d69a7a66afd4f6bba9e5cf241c815`
- [results.json](../../artifacts/2026-10-17-optimized-store/points/new-retained/results.json) — `7c134ed364fb0037f72968e9f557d6a9af96ac45a3e39e4a651262956c902a05`
- [results.json](../../artifacts/2026-10-16-compact-private-access/points-candidate/new-stable/results.json) — `332b05bc23df136599b2b610c879fa2e75591f4093ce5f34cbbd6b30ac5a1e59`
- [results.json](../../artifacts/2026-10-17-optimized-store/points/new-stable/results.json) — `290d8a7e49bd72abbb00101eb89500a4b68b8a5afee1a5a2c8ddbd94657edc2d`
- [native-summary.json](../../artifacts/2026-10-17-optimized-store/qualification/native-summary.json) — `94d1ccc95238f8aaad9ef2362443761582fa5a9909ac423bf43590a1f12df9f9`
- [ic-report.json](../../artifacts/2026-10-17-optimized-store/qualification/ic-report.json) — `534f29a016666e9594f613b7c4b0703eb76983158a94d8e22495fd929f617a94`
- [apps-report.json](../../artifacts/2026-10-17-optimized-store/qualification/apps-report.json) — `ccf0280041b41f93dd22127a90466000ed4d1f2d4a1d2873afe4f0cba8cc5e08`
- [execution-provenance.json](../../artifacts/2026-10-17-optimized-store/qualification/execution-provenance.json) — `914d9882362f8514a8f295601160f785444721b6c7cbd1514d1dd0c1e1219f69`
- [qualification.md](../../artifacts/2026-10-17-optimized-store/qualification.md) — `b5d412eb7c5c646025b68a2cfd311a9f3a6a792ead2932dd76b123a52a6d01b5`
- [report.md](../../artifacts/2026-10-17-performance-candidates/allocator-handoff/report.md) — `d318300f41817c4fba5ae4d9bc67826c44ad25e512084bd77475d97003687b49`
- [report.md](../../artifacts/2026-10-17-performance-candidates/cached-store/report.md) — `3c4231ed2921bc6dbf3470168063200ea754082b6f499b6240220aff6be33650`
- [report.md](../../artifacts/2026-10-17-performance-candidates/cached-store-admission/report.md) — `c215ac29d0e3a311375e45f11d43f733f7c6c68e5672602bf1e1031d665c96ef`
- [report.md](../../artifacts/2026-10-17-performance-candidates/prefix-clear/report.md) — `5c501392ce1e551996df1623acece61e25821f50d78613640a95d727c2d0faeb`
- [report.md](../../artifacts/2026-10-17-performance-candidates/packed-branches/report.md) — `514743ac39251ba3af7a21a11f2bd35229273b4be973c273cb5a5f2697c25c1f`
- [report.md](../../artifacts/2026-10-17-performance-candidates/sequence-header/report.md) — `13240cd1b955733109c2befc72d9a7a22a4b0bdbbd99cfb255fc2bad33ddd32a`
- [README.md](../../../experiments/2026-10-17-metadata/stable-only/README.md) — `785f2ae06ffa70ff3df74384edcef0c1deffaf0e925c0c9e476c7f4d6d40a2ad`
- [report.md](../../artifacts/2026-10-17-performance-candidates/pooled-leaves/report.md) — `71a92ce17ed2e5145e8c3d1505003b238fa4b432877284c4ee51f11dd2a34eaa`
- [report.md](../../artifacts/2026-10-17-performance-candidates/fused-read/report.md) — `3a4a41d4138b15fe752b2738a28f9a010a436b4599595836ca403299ffa59cf2`
- [report.md](../../artifacts/2026-10-17-performance-candidates/no-actor/report.md) — `10621aa1d43917fbfc9487ccbbe0be414e9e12bad393002d21bfc87f41774903`

Report generator SHA-256: `6116d1125908afce0122996877fea6db4f991c949e3b8dbbc76217f0eeec29cd`. Frozen measurements were read only.
