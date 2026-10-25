# Combined Store and collection comparison

Against pinned baseline `bench/results/2026-10-17-005041/merged/api.json` at commit `d8635bfe951e98561d0b25703155a030d6e7054d`: **1,986 improved, 18 regressed and 0 unchanged body rows**. The full suite covers all nine collection families, both placements, 100/10,000/100,000 sizes and three trials: 2,004 cases / 6,012 verified samples.

Of the 1,986 improved body rows, 199 improve by at least 1%; the remaining 1,787 improve by less than 1%. The headline win count includes those small improvements.

These are combined before/after results, not additive attribution to standalone experiments. Case counts weight each workload equally and are not an aggregate application speedup.

Read workloads use immutable Store access **inside the update endpoint `api_measure`**; they do not measure actual query execution. Body includes scope entry/exit but excludes Candid decoding/encoding and host verification/oracles. Inner excludes scope entry/exit. Neither is a whole IC-call cost. Multi-message cases sum bounded calls; batch totals are not single-operation costs.

RTree full paged loops run within one update using an in-memory cursor, so transient admission survives between pages. They do not measure client pagination across messages: decoded cursors readmit their frames.

Candidate body and inner counters repeat exactly across three trials; population memory metrics repeat exactly. [Full per-operation report](bench-2026-10-17-014045.md).

## Every collection family

Counts below are improved / regressed / unchanged, separately for body and inner.

| Collection | Placement | Body rows | Inner rows |
|---|---|---:|---:|
| map | retained | 272 / 4 / 0 | 272 / 4 / 0 |
| map | stable | 271 / 5 / 0 | 271 / 5 / 0 |
| set | retained | 177 / 3 / 0 | 177 / 3 / 0 |
| set | stable | 180 / 0 / 0 | 180 / 0 / 0 |
| deque | retained | 111 / 0 / 0 | 111 / 0 / 0 |
| deque | stable | 111 / 0 / 0 | 111 / 0 / 0 |
| history-ring | retained | 87 / 0 / 0 | 87 / 0 / 0 |
| history-ring | stable | 87 / 0 / 0 | 87 / 0 / 0 |
| append-log | retained | 96 / 0 / 0 | 96 / 0 / 0 |
| append-log | stable | 96 / 0 / 0 | 96 / 0 / 0 |
| node-store | retained | 87 / 6 / 0 | 87 / 6 / 0 |
| node-store | stable | 93 / 0 / 0 | 93 / 0 / 0 |
| rtree | retained | 66 / 0 / 0 | 66 / 0 / 0 |
| rtree | stable | 66 / 0 / 0 | 66 / 0 / 0 |
| cell | retained | 27 / 0 / 0 | 27 / 0 / 0 |
| cell | stable | 27 / 0 / 0 | 27 / 0 / 0 |
| blob | retained | 66 / 0 / 0 | 66 / 0 / 0 |
| blob | stable | 66 / 0 / 0 | 66 / 0 / 0 |

Baseline Map points retain their original pre-correction source manifest. The [explicit test-only refreeze proof](../../artifacts/2026-10-17-optimized-store/test-only-refreeze.json) links those points to the accepted baseline full run: only `tests/tree_access.rs` changed; all 18 Wasms, API runner and complete compiler-input audit are identical. The original partial baseline run remains cancelled; candidate points require exact candidate source identity.

## Matched 100,000-entry Map points

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 657,306 | 656,804 | -502 | 571,841 | 571,339 | -502 |
| map / retained | 100,000 | lookup-hit position median | 388,999 | 387,820 | -1,179 | 303,364 | 301,961 | -1,403 |
| map / retained | 100,000 | lookup-miss position median | 351,127 | 349,948 | -1,179 | 265,492 | 264,089 | -1,403 |
| map / stable | 100,000 | insert-new position median | 626,980 | 626,361 | -619 | 541,413 | 540,794 | -619 |
| map / stable | 100,000 | lookup-hit position median | 202,454.5 | 200,896.5 | -1,558 | 116,717.5 | 114,935.5 | -1,782 |
| map / stable | 100,000 | lookup-miss position median | 204,652 | 203,094 | -1,558 | 118,915 | 117,133 | -1,782 |
| map / retained | 100,000 | insert-new-batch32-append | 2,985,162 | 2,983,668 | -1,494 | 2,899,708 | 2,898,214 | -1,494 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,468,896 | 3,467,898 | -998 | 3,383,442 | 3,382,444 | -998 |
| map / retained | 100,000 | insert-new-batch32-scatter | 10,722,431 | 10,720,441 | -1,990 | 10,636,977 | 10,634,987 | -1,990 |
| map / retained | 100,000 | insert-new-rank-99999 | 620,489 | 619,987 | -502 | 535,024 | 534,522 | -502 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,007,716 | 1,006,718 | -998 | 922,251 | 921,253 | -998 |
| map / stable | 100,000 | insert-new-batch32-append | 3,503,035 | 3,501,424 | -1,611 | 3,417,479 | 3,415,868 | -1,611 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 3,989,708 | 3,988,593 | -1,115 | 3,904,152 | 3,903,037 | -1,115 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,282,531 | 10,280,424 | -2,107 | 10,196,975 | 10,194,868 | -2,107 |
| map / stable | 100,000 | insert-new-rank-99999 | 633,298 | 632,679 | -619 | 547,731 | 547,112 | -619 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,102,748 | 1,101,633 | -1,115 | 1,017,181 | 1,016,066 | -1,115 |

Eight hit/insert positions and four misses use a restored, fully verified population before each update. The separate historical split candidate does not assert the current tree shape. Batch 32 rows contain 32 inserts in one call.

## Representative operations at every size

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100 | get_hit_single | 103,989 | 102,638 | -1,351 | 18,176 | 16,811 | -1,365 |
| map / stable | 100 | get_hit_single | 193,896 | 192,403 | -1,493 | 107,981 | 106,237 | -1,744 |
| map / retained | 100 | put_new_single | 211,186 | 210,684 | -502 | 125,412 | 124,910 | -502 |
| map / stable | 100 | put_new_single | 380,750 | 380,131 | -619 | 294,637 | 294,018 | -619 |
| map / retained | 10,000 | get_hit_single | 428,614 | 427,263 | -1,351 | 342,801 | 341,436 | -1,365 |
| map / stable | 10,000 | get_hit_single | 202,009 | 200,516 | -1,493 | 116,094 | 114,350 | -1,744 |
| map / retained | 10,000 | put_new_single | 697,935 | 697,433 | -502 | 612,161 | 611,659 | -502 |
| map / stable | 10,000 | put_new_single | 630,762 | 630,143 | -619 | 544,649 | 544,030 | -619 |
| map / retained | 100,000 | get_hit_single | 434,657 | 433,306 | -1,351 | 348,844 | 347,479 | -1,365 |
| map / stable | 100,000 | get_hit_single | 208,052 | 206,559 | -1,493 | 122,137 | 120,393 | -1,744 |
| map / retained | 100,000 | put_new_single | 692,498 | 691,996 | -502 | 606,724 | 606,222 | -502 |
| map / stable | 100,000 | put_new_single | 625,325 | 624,706 | -619 | 539,212 | 538,593 | -619 |
| set / retained | 100 | contains-hit-32 | 303,996 | 296,218 | -7,778 | 218,183 | 210,422 | -7,761 |
| set / stable | 100 | contains-hit-32 | 606,315 | 605,381 | -934 | 520,400 | 519,235 | -1,165 |
| set / retained | 100 | insert-new-one | 213,671 | 213,169 | -502 | 127,897 | 127,395 | -502 |
| set / stable | 100 | insert-new-one | 383,328 | 382,709 | -619 | 297,215 | 296,596 | -619 |
| set / retained | 10,000 | contains-hit-32 | 502,657 | 494,097 | -8,560 | 416,962 | 408,415 | -8,547 |
| set / stable | 10,000 | contains-hit-32 | 916,829 | 914,865 | -1,964 | 830,784 | 828,833 | -1,951 |
| set / retained | 10,000 | insert-new-one | 547,012 | 546,510 | -502 | 461,238 | 460,736 | -502 |
| set / stable | 10,000 | insert-new-one | 480,157 | 479,538 | -619 | 394,044 | 393,425 | -619 |
| set / retained | 100,000 | contains-hit-32 | 547,599 | 539,039 | -8,560 | 461,904 | 453,357 | -8,547 |
| set / stable | 100,000 | contains-hit-32 | 1,041,771 | 1,039,807 | -1,964 | 955,726 | 953,775 | -1,951 |
| set / retained | 100,000 | insert-new-one | 545,974 | 545,472 | -502 | 460,200 | 459,698 | -502 |
| set / stable | 100,000 | insert-new-one | 479,119 | 478,500 | -619 | 393,006 | 392,387 | -619 |
| deque / retained | 100 | get_hit_single | 99,186 | 98,869 | -317 | 13,740 | 13,426 | -314 |
| deque / stable | 100 | get_hit_single | 180,057 | 179,740 | -317 | 94,389 | 94,075 | -314 |
| deque / retained | 100 | push_back_single | 178,534 | 178,401 | -133 | 93,063 | 92,930 | -133 |
| deque / stable | 100 | push_back_single | 339,296 | 339,163 | -133 | 253,603 | 253,470 | -133 |
| deque / retained | 10,000 | get_hit_single | 179,548 | 179,231 | -317 | 94,102 | 93,788 | -314 |
| deque / stable | 10,000 | get_hit_single | 180,331 | 180,014 | -317 | 94,663 | 94,349 | -314 |
| deque / retained | 10,000 | push_back_single | 349,001 | 348,653 | -348 | 263,530 | 263,182 | -348 |
| deque / stable | 10,000 | push_back_single | 508,565 | 508,217 | -348 | 422,872 | 422,524 | -348 |
| deque / retained | 100,000 | get_hit_single | 259,910 | 259,593 | -317 | 174,464 | 174,150 | -314 |
| deque / stable | 100,000 | get_hit_single | 260,605 | 260,288 | -317 | 174,937 | 174,623 | -314 |
| deque / retained | 100,000 | push_back_single | 338,534 | 338,401 | -133 | 253,063 | 252,930 | -133 |
| deque / stable | 100,000 | push_back_single | 419,296 | 419,163 | -133 | 333,603 | 333,470 | -133 |
| history-ring / retained | 100 | get_hit_single | 99,184 | 98,867 | -317 | 13,738 | 13,424 | -314 |
| history-ring / stable | 100 | get_hit_single | 180,055 | 179,738 | -317 | 94,387 | 94,073 | -314 |
| history-ring / retained | 100 | push_overwrite_single | 179,090 | 178,957 | -133 | 93,562 | 93,429 | -133 |
| history-ring / stable | 100 | push_overwrite_single | 339,759 | 339,626 | -133 | 254,009 | 253,876 | -133 |
| history-ring / retained | 10,000 | get_hit_single | 179,546 | 179,229 | -317 | 94,100 | 93,786 | -314 |
| history-ring / stable | 10,000 | get_hit_single | 180,329 | 180,012 | -317 | 94,661 | 94,347 | -314 |
| history-ring / retained | 10,000 | push_overwrite_single | 349,108 | 348,760 | -348 | 263,580 | 263,232 | -348 |
| history-ring / stable | 10,000 | push_overwrite_single | 508,672 | 508,324 | -348 | 422,922 | 422,574 | -348 |
| history-ring / retained | 100,000 | get_hit_single | 259,908 | 259,591 | -317 | 174,462 | 174,148 | -314 |
| history-ring / stable | 100,000 | get_hit_single | 260,603 | 260,286 | -317 | 174,935 | 174,621 | -314 |
| history-ring / retained | 100,000 | push_overwrite_single | 339,090 | 338,957 | -133 | 253,562 | 253,429 | -133 |
| history-ring / stable | 100,000 | push_overwrite_single | 499,759 | 499,626 | -133 | 414,009 | 413,876 | -133 |
| append-log / retained | 100 | get_hit_single | 99,206 | 98,889 | -317 | 13,760 | 13,446 | -314 |
| append-log / stable | 100 | get_hit_single | 180,077 | 179,760 | -317 | 94,409 | 94,095 | -314 |
| append-log / retained | 100 | append_single | 179,378 | 179,245 | -133 | 93,860 | 93,727 | -133 |
| append-log / stable | 100 | append_single | 340,140 | 340,007 | -133 | 254,400 | 254,267 | -133 |
| append-log / retained | 10,000 | get_hit_single | 179,568 | 179,251 | -317 | 94,122 | 93,808 | -314 |
| append-log / stable | 10,000 | get_hit_single | 180,351 | 180,034 | -317 | 94,683 | 94,369 | -314 |
| append-log / retained | 10,000 | append_single | 349,845 | 349,497 | -348 | 264,327 | 263,979 | -348 |
| append-log / stable | 10,000 | append_single | 509,409 | 509,061 | -348 | 423,669 | 423,321 | -348 |
| append-log / retained | 100,000 | get_hit_single | 259,930 | 259,613 | -317 | 174,484 | 174,170 | -314 |
| append-log / stable | 100,000 | get_hit_single | 260,625 | 260,308 | -317 | 174,957 | 174,643 | -314 |
| append-log / retained | 100,000 | append_single | 339,378 | 339,245 | -133 | 253,860 | 253,727 | -133 |
| append-log / stable | 100,000 | append_single | 420,140 | 420,007 | -133 | 334,400 | 334,267 | -133 |
| node-store / retained | 100 | get-single | 104,637 | 102,982 | -1,655 | 18,824 | 17,300 | -1,524 |
| node-store / stable | 100 | get-single | 194,838 | 193,325 | -1,513 | 108,923 | 107,169 | -1,754 |
| node-store / retained | 100 | insert-single | 222,889 | 222,387 | -502 | 136,814 | 136,312 | -502 |
| node-store / stable | 100 | insert-single | 392,027 | 391,408 | -619 | 305,722 | 305,103 | -619 |
| node-store / retained | 10,000 | get-single | 348,581 | 346,918 | -1,663 | 262,524 | 260,881 | -1,643 |
| node-store / stable | 10,000 | get-single | 202,775 | 200,749 | -2,026 | 116,350 | 114,330 | -2,020 |
| node-store / retained | 10,000 | insert-single | 866,074 | 865,076 | -998 | 779,621 | 778,623 | -998 |
| node-store / stable | 10,000 | insert-single | 956,360 | 955,245 | -1,115 | 869,672 | 868,557 | -1,115 |
| node-store / retained | 100,000 | get-single | 425,892 | 424,207 | -1,685 | 339,842 | 338,167 | -1,675 |
| node-store / stable | 100,000 | get-single | 200,196 | 198,148 | -2,048 | 113,777 | 111,742 | -2,035 |
| node-store / retained | 100,000 | insert-single | 856,512 | 855,514 | -998 | 770,079 | 769,081 | -998 |
| node-store / stable | 100,000 | insert-single | 954,516 | 953,401 | -1,115 | 867,723 | 866,608 | -1,115 |
| rtree / retained | 100 | search-point-hit | 121,353 | 113,202 | -8,151 | 35,540 | 27,375 | -8,165 |
| rtree / stable | 100 | search-point-hit | 206,745 | 197,976 | -8,769 | 120,565 | 111,792 | -8,773 |
| rtree / retained | 100 | insert-single | 208,237 | 199,342 | -8,895 | 122,341 | 113,446 | -8,895 |
| rtree / stable | 100 | insert-single | 372,055 | 363,164 | -8,891 | 285,851 | 276,960 | -8,891 |
| rtree / retained | 10,000 | search-point-hit | 958,535 | 879,167 | -79,368 | 871,890 | 793,340 | -78,550 |
| rtree / stable | 10,000 | search-point-hit | 738,699 | 653,814 | -84,885 | 651,683 | 567,620 | -84,063 |
| rtree / retained | 10,000 | insert-single | 1,045,522 | 1,021,507 | -24,015 | 959,626 | 935,611 | -24,015 |
| rtree / stable | 10,000 | insert-single | 1,130,136 | 1,106,350 | -23,786 | 1,044,018 | 1,020,232 | -23,786 |
| rtree / retained | 100,000 | search-point-hit | 2,348,984 | 2,150,468 | -198,516 | 2,262,167 | 2,064,641 | -197,526 |
| rtree / stable | 100,000 | search-point-hit | 1,832,918 | 1,619,169 | -213,749 | 1,745,730 | 1,532,975 | -212,755 |
| rtree / retained | 100,000 | insert-single | 1,225,010 | 1,191,615 | -33,395 | 1,139,114 | 1,105,719 | -33,395 |
| rtree / stable | 100,000 | insert-single | 1,309,468 | 1,276,383 | -33,085 | 1,223,350 | 1,190,265 | -33,085 |
| cell / retained | 100 | get | 101,911 | 101,525 | -386 | 16,091 | 15,712 | -379 |
| cell / stable | 100 | get | 184,357 | 183,971 | -386 | 98,214 | 97,835 | -379 |
| cell / retained | 100 | set_same_size | 181,435 | 181,196 | -239 | 95,645 | 95,406 | -239 |
| cell / stable | 100 | set_same_size | 342,123 | 341,884 | -239 | 256,111 | 255,872 | -239 |
| cell / retained | 10,000 | get | 280,545 | 280,159 | -386 | 194,725 | 194,346 | -379 |
| cell / stable | 10,000 | get | 382,620 | 382,234 | -386 | 296,450 | 296,071 | -379 |
| cell / retained | 10,000 | set_same_size | 370,826 | 370,587 | -239 | 284,748 | 284,509 | -239 |
| cell / stable | 10,000 | set_same_size | 531,739 | 531,500 | -239 | 445,325 | 445,086 | -239 |
| cell / retained | 100,000 | get | 1,420,545 | 1,420,159 | -386 | 1,334,725 | 1,334,346 | -379 |
| cell / stable | 100,000 | get | 2,022,620 | 2,022,234 | -386 | 1,936,450 | 1,936,071 | -379 |
| cell / retained | 100,000 | set_same_size | 1,280,826 | 1,280,587 | -239 | 1,194,748 | 1,194,509 | -239 |
| cell / stable | 100,000 | set_same_size | 1,361,739 | 1,361,500 | -239 | 1,275,325 | 1,275,086 | -239 |
| blob / retained | 100 | read_range_middle128 | 106,319 | 105,012 | -1,307 | 20,581 | 19,271 | -1,310 |
| blob / stable | 100 | read_range_middle128 | 186,695 | 185,394 | -1,301 | 100,735 | 99,431 | -1,304 |
| blob / retained | 100 | append_chunk16000 | 392,608 | 392,249 | -359 | 306,938 | 306,579 | -359 |
| blob / stable | 100 | append_chunk16000 | 551,892 | 551,533 | -359 | 466,000 | 465,641 | -359 |
| blob / retained | 10,000 | read_range_middle128 | 107,117 | 105,799 | -1,318 | 21,379 | 20,058 | -1,321 |
| blob / stable | 10,000 | read_range_middle128 | 187,493 | 186,181 | -1,312 | 101,533 | 100,218 | -1,315 |
| blob / retained | 10,000 | append_chunk16000 | 392,591 | 392,232 | -359 | 306,938 | 306,579 | -359 |
| blob / stable | 10,000 | append_chunk16000 | 551,875 | 551,516 | -359 | 466,000 | 465,641 | -359 |
| blob / retained | 100,000 | read_range_middle128 | 187,871 | 186,302 | -1,569 | 101,879 | 100,306 | -1,573 |
| blob / stable | 100,000 | read_range_middle128 | 268,247 | 266,684 | -1,563 | 182,033 | 180,466 | -1,567 |
| blob / retained | 100,000 | append_chunk16000 | 392,627 | 392,268 | -359 | 306,958 | 306,599 | -359 |
| blob / stable | 100,000 | append_chunk16000 | 715,063 | 714,704 | -359 | 629,172 | 628,813 | -359 |

Set hit rows are batches of 32 keys; Cell `get` reads the indicated byte size. Exact operation counts, units and message counts remain in the linked full report/CSV.

## All full-suite regressions in either body or inner

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 10,000 | keys_range_rev_seek75_page32 | 486,087 | 486,835 | 748 | 400,278 | 401,008 | 730 |
| map / retained | 10,000 | range_rev_seek75_page32 | 664,267 | 665,015 | 748 | 578,458 | 579,188 | 730 |
| map / retained | 10,000 | read_keys_rev_seek75_page32 | 486,454 | 487,191 | 737 | 400,645 | 401,364 | 719 |
| map / retained | 10,000 | read_page_rev_seek75_page32 | 663,083 | 663,811 | 728 | 577,274 | 577,984 | 710 |
| map / stable | 100,000 | reverse_cursor_keys_seek75_page32 | 268,874 | 269,284 | 410 | 182,841 | 183,118 | 277 |
| map / stable | 100,000 | reverse_cursor_values_seek75_page32 | 281,653 | 282,063 | 410 | 195,620 | 195,897 | 277 |
| map / stable | 100,000 | reverse_keys_try_next_seek75_page32 | 268,388 | 268,798 | 410 | 182,355 | 182,632 | 277 |
| map / stable | 100,000 | reverse_try_next_key_seek75_page32 | 268,378 | 268,788 | 410 | 182,345 | 182,622 | 277 |
| map / stable | 100,000 | reverse_values_try_next_seek75_page32 | 280,622 | 281,032 | 410 | 194,589 | 194,866 | 277 |
| node-store / retained | 100 | scan-after-removed | 243,832 | 246,920 | 3,088 | 157,754 | 160,973 | 3,219 |
| node-store / retained | 100 | scan-prefix | 231,102 | 234,682 | 3,580 | 145,278 | 148,735 | 3,457 |
| node-store / retained | 100,000 | scan-after-removed | 498,660 | 499,609 | 949 | 412,706 | 413,662 | 956 |
| node-store / retained | 100,000 | scan-middle | 568,345 | 575,679 | 7,334 | 482,520 | 489,781 | 7,261 |
| node-store / retained | 100,000 | scan-pages-256 | 133,658,256 | 134,610,446 | 952,190 | 133,572,206 | 134,524,406 | 952,200 |
| node-store / retained | 100,000 | scan-prefix | 320,033 | 326,136 | 6,103 | 234,208 | 240,238 | 6,030 |
| set / retained | 10,000 | read-page-reverse-middle-32 | 483,916 | 483,984 | 68 | 398,135 | 398,157 | 22 |
| set / retained | 100,000 | range-reverse-middle-32 | 589,269 | 589,575 | 306 | 503,473 | 503,748 | 275 |
| set / retained | 100,000 | read-page-reverse-middle-32 | 588,768 | 589,194 | 426 | 502,987 | 503,367 | 380 |

## All point regressions in either body or inner

No row regresses in either measured interval.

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

All common population counters are in [population-memory-comparison.csv](../../artifacts/2026-10-17-round2/combined/comparison/population-memory-comparison.csv); unavailable counters remain unavailable.

## Standalone experiments and qualification

Dispositions are supplied by the measurement owner and explained in [the round decision record](../../../experiments/2026-10-17-collection-notes/2026-10-17-round2-optimization.md). Standalone gains are not summed to predict the combined result.

| Disposition | Experiment evidence |
|---|---|
| accepted | [read-codegen](../../artifacts/2026-10-17-round2/read-codegen/report.md) |
| accepted | [scalar-inline](../../artifacts/2026-10-17-round2/scalar-inline/report.md) |
| accepted | [compact-read](../../artifacts/2026-10-17-round2/compact-read/report.md) |
| accepted | [rtree-access](../../artifacts/2026-10-17-round2/rtree-access/report.md) |
| rejected | [inline-four](../../artifacts/2026-10-17-round2/inline-four/report.md) |
| rejected | [sequence-windows](../../artifacts/2026-10-17-round2/sequence-windows/report.md) |
| rejected | [allocator-stripes](../../artifacts/2026-10-17-round2/allocator-stripes/report.md) |

Qualification evidence:

- [native](../../artifacts/2026-10-17-round2/qualification/native-summary.json)
- [ic](../../artifacts/2026-10-17-round2/qualification/qualification.md)
- [ic-raw](../../artifacts/2026-10-17-round2/qualification/ic-report.json)
- [apps](../../artifacts/2026-10-17-round2/qualification/apps-report.json)
- [provenance](../../artifacts/2026-10-17-round2/qualification/execution-provenance.json)
- [cleanup](../../artifacts/2026-10-17-round2/qualification/execution.json)

## Exact inputs

- [api.json](../results/2026-10-17-005041/merged/api.json) — `3728d40d1ebe26763e3862278e0d406470abe1530689836ec342c056bed256bc`
- [api.json](../results/2026-10-17-014045/merged/api.json) — `88eb5be5f18c4f36283ac5e1742678aab13112cc654db892def18e220615d02b`
- [api-comparison.json](../../artifacts/2026-10-17-round2/combined/comparison/api-comparison.json) — `b9fd97f86f115cf3993d560a5ee24022e23816d0ff45443cd1cc4c371fe333f1`
- [api-comparison.csv](../../artifacts/2026-10-17-round2/combined/comparison/api-comparison.csv) — `522f81217ce201403abe551cd9e424a97591d900072ed6a8ed3141acf783d27e`
- [population-memory-comparison.csv](../../artifacts/2026-10-17-round2/combined/comparison/population-memory-comparison.csv) — `1d1e8f1d7acf758dc5b285123c065afce80a6dffbbf05d0ba6c1efd6dfe3ade5`
- [points-comparison.json](../../artifacts/2026-10-17-round2/combined/points-comparison.json) — `7c993bffa75ec81f9720660d8946af200c119ebe8fb31ac52765ab8c4f167348`
- [bench-2026-10-17-014045.md](bench-2026-10-17-014045.md) — `efc71aa7d7a8f331ec5c28e7de3611d267f26d6f4d11e4505d019345ba32b87e`
- [2026-10-17-round2-optimization.md](../../../experiments/2026-10-17-collection-notes/2026-10-17-round2-optimization.md) — `959c49d877aea2cdf42be63407258cc36bbc6b27f33369c5532c83cb08915274`
- [baseline.json](../../artifacts/2026-10-17-round2/baseline.json) — `5eed7f7213b88af3102d6a692ffce4c2c4d45ee01aef8d9b4b6a60cd938f4217`
- [source-manifest.json](../results/2026-10-17-005041/source-manifest.json) — `546abe0786f2f4b0ed17546dbabc77f5dba6559fe2904a1fac78d9c773c524eb`
- [compiler-input-audit.json](../results/2026-10-17-005041/compiler-input-audit.json) — `79e217d6536794ff234c6f1c854d68ff065dcb4a99b02976c594583480bbe9da`
- [parallel-plan.json](../results/2026-10-17-005041/parallel-plan.json) — `ab4e13c647b978bb631c036ca6a554e1a36004040fc18299d58d15bd3a118beb`
- [source.json](../../artifacts/2026-10-17-optimized-store/qualification/source.json) — `3c2958079c5c31af2cd9348313a856bdf7eea2349098817c994bab708f8ae4ad`
- [execution-provenance.json](../../artifacts/2026-10-17-optimized-store/qualification/execution-provenance.json) — `914d9882362f8514a8f295601160f785444721b6c7cbd1514d1dd0c1e1219f69`
- [results.json](../../artifacts/2026-10-17-optimized-store/points/new-retained/results.json) — `7c134ed364fb0037f72968e9f557d6a9af96ac45a3e39e4a651262956c902a05`
- [results.json](../../artifacts/2026-10-17-optimized-store/points/new-stable/results.json) — `290d8a7e49bd72abbb00101eb89500a4b68b8a5afee1a5a2c8ddbd94657edc2d`
- [points-comparison.json](../../artifacts/2026-10-17-optimized-store/points-comparison.json) — `e971e3547eb7f513589276376f9f6ec119093df90c122a2dcdf5894ecb646cea`
- [test-only-refreeze.json](../../artifacts/2026-10-17-optimized-store/test-only-refreeze.json) — `66c499c2e15e75bbbd008a43d41ee11c2249a5845d0980572c1f173760e04095`
- [results.json](../../artifacts/2026-10-17-round2/combined/points/new-retained/results.json) — `86ad986119294638efed029795627dd1d7b19e651aee997994a568a9bb6d49b5`
- [results.json](../../artifacts/2026-10-17-round2/combined/points/new-stable/results.json) — `19f9bf59048b3831ce5d536a03575e01c5ad8411846d9745104479f3a58bafdf`
- [native-summary.json](../../artifacts/2026-10-17-round2/qualification/native-summary.json) — `e99066193d2ce82863f932770f79c9ae0bb9fe9d3ee9f4187d364fe0a5e9a7a6`
- [qualification.md](../../artifacts/2026-10-17-round2/qualification/qualification.md) — `8c42c0cbf469fe2fb6feb242d500db407bf07ff7b5c7d3b0a7f6b35db582b6ed`
- [ic-report.json](../../artifacts/2026-10-17-round2/qualification/ic-report.json) — `10a6f00dbde21fca941c1accb79975f1ed6d24e4bd01b9c572b095f8122323aa`
- [apps-report.json](../../artifacts/2026-10-17-round2/qualification/apps-report.json) — `b38ada6a42f53508e4b83ceddebc4da9301ad6aa7e48de8ffd465f8076160c73`
- [execution-provenance.json](../../artifacts/2026-10-17-round2/qualification/execution-provenance.json) — `5fa6a1e16d95eab980b0d66d2c1abad125b657db33371ccfaf981879caedd13d`
- [execution.json](../../artifacts/2026-10-17-round2/qualification/execution.json) — `1c19c807bf85be85ab6ff56c810030637952db98096f1bbeb88327f86d0389a4`
- [report.md](../../artifacts/2026-10-17-round2/read-codegen/report.md) — `054e56226ff9d00269a9e82d331b95b7eea26d3f9e3d1a29fd79f474003b3558`
- [report.md](../../artifacts/2026-10-17-round2/scalar-inline/report.md) — `cc5a2a731efbcb0a91cdb4d61965665f370e107e30967fe72de21b8f497502e2`
- [report.md](../../artifacts/2026-10-17-round2/compact-read/report.md) — `b1f936f559f80157ecb7e144ea56706126a13c087f664953b279861a338d7077`
- [report.md](../../artifacts/2026-10-17-round2/rtree-access/report.md) — `4bc8288aba006448f7e466244d7011d1ec93f712e02a2e3acf78f4e3d8097c7b`
- [report.md](../../artifacts/2026-10-17-round2/inline-four/report.md) — `67d6847e32b0b63a3605bf76c22d04bf0f455918d0321cace06a70366a746b36`
- [report.md](../../artifacts/2026-10-17-round2/sequence-windows/report.md) — `30106a4539c01b368388a54f7d5c483e92880c3fb52bbc39426e0467cda7d038`
- [report.md](../../artifacts/2026-10-17-round2/allocator-stripes/report.md) — `8e60b85d541d66ab4e12399ae99464a0221df5acd7f247d65be3313f98fd809c`

Report generator SHA-256: `fc9e56dffa37c5a44fb23c45981f9f4279b106a2ad20257dbb94e83e1ddce1bf`; reused validator SHA-256: `6116d1125908afce0122996877fea6db4f991c949e3b8dbbc76217f0eeec29cd`. Frozen measurements were read only.
