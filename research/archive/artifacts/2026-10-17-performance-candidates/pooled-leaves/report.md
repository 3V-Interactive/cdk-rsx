# pooled-leaves

**18-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **standalone**. Small split-right Map leaf indexes use generic private pool; leftmost/root/branches remain ordinary allocations. Map schema5. SDK/allocator/prefix/packed-branch candidates absent. Base commit: `acbb2d7b46bbf7d06575b63801cc26e57fffd836`.

The gate has 1,098 cases and 1,098 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 392 / 688 / 18 | 392 / 688 / 18 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 667,714 | 555,875 | -111,839 | 572,537 | 460,698 | -111,839 |
| map / retained | 100,000 | lookup-hit position median | 395,563 | 356,528.5 | -39,034.5 | 303,422 | 264,387.5 | -39,034.5 |
| map / retained | 100,000 | lookup-miss position median | 357,691 | 357,765 | 74 | 265,550 | 265,624 | 74 |
| map / stable | 100,000 | insert-new position median | 717,382 | 720,671 | 3,289 | 621,995 | 625,284 | 3,289 |
| map / stable | 100,000 | lookup-hit position median | 288,970.5 | 289,044.5 | 74 | 196,371.5 | 196,445.5 | 74 |
| map / stable | 100,000 | lookup-miss position median | 291,168 | 291,242 | 74 | 198,569 | 198,643 | 74 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 3,210,716 | 4,058,858 | 848,142 | 3,115,550 | 3,963,692 | 848,142 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,583,277 | 3,263,098 | -320,179 | 3,488,111 | 3,167,932 | -320,179 |
| map / retained | 100,000 | insert-new-batch32-scatter | 11,044,213 | 10,696,686 | -347,527 | 10,949,047 | 10,601,520 | -347,527 |
| map / retained | 100,000 | insert-new-rank-99999 | 630,897 | 711,003 | 80,106 | 535,720 | 615,826 | 80,106 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,095,804 | 1,092,556 | -3,248 | 1,000,627 | 997,379 | -3,248 |
| map / stable | 100,000 | insert-new-batch32-append | 3,728,702 | 4,530,168 | 801,466 | 3,633,326 | 4,434,792 | 801,466 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 4,105,929 | 3,947,043 | -158,886 | 4,010,553 | 3,851,667 | -158,886 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,604,180 | 11,008,489 | 404,309 | 10,508,804 | 10,913,113 | 404,309 |
| map / stable | 100,000 | insert-new-rank-99999 | 723,700 | 723,806 | 106 | 628,313 | 628,419 | 106 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,270,584 | 1,268,629 | -1,955 | 1,175,197 | 1,173,242 | -1,955 |

All point regressions in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 3,210,716 | 4,058,858 | 848,142 | 3,115,550 | 3,963,692 | 848,142 |
| map / stable | 100,000 | insert-new-batch32-append | 3,728,702 | 4,530,168 | 801,466 | 3,633,326 | 4,434,792 | 801,466 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,604,180 | 11,008,489 | 404,309 | 10,508,804 | 10,913,113 | 404,309 |
| map / retained | 100,000 | insert-new-rank-0 | 307,922 | 308,058 | 136 | 212,745 | 212,881 | 136 |
| map / stable | 100,000 | insert-new-rank-0 | 480,725 | 480,861 | 136 | 385,338 | 385,474 | 136 |
| map / stable | 100,000 | insert-new-rank-24999 | 731,352 | 731,458 | 106 | 635,965 | 636,071 | 106 |
| map / stable | 100,000 | insert-new-rank-49999 | 717,430 | 717,536 | 106 | 622,043 | 622,149 | 106 |
| map / stable | 100,000 | insert-new-rank-50000 | 717,334 | 717,440 | 106 | 621,947 | 622,053 | 106 |
| map / retained | 100,000 | insert-new-rank-6249 | 552,989 | 553,095 | 106 | 457,812 | 457,918 | 106 |
| map / stable | 100,000 | insert-new-rank-6249 | 485,792 | 485,898 | 106 | 390,405 | 390,511 | 106 |
| map / retained | 100,000 | insert-new-rank-74999 | 719,077 | 719,183 | 106 | 623,900 | 624,006 | 106 |
| map / stable | 100,000 | insert-new-rank-74999 | 731,880 | 731,986 | 106 | 636,493 | 636,599 | 106 |
| map / retained | 100,000 | insert-new-rank-93749 | 559,789 | 719,895 | 160,106 | 464,612 | 624,718 | 160,106 |
| map / stable | 100,000 | insert-new-rank-93749 | 572,592 | 732,698 | 160,106 | 477,205 | 637,311 | 160,106 |
| map / retained | 100,000 | insert-new-rank-99999 | 630,897 | 711,003 | 80,106 | 535,720 | 615,826 | 80,106 |
| map / stable | 100,000 | insert-new-rank-99999 | 723,700 | 723,806 | 106 | 628,313 | 628,419 | 106 |
| map / retained | 100,000 | lookup-hit-rank-0 | 190,200 | 190,289 | 89 | 98,059 | 98,148 | 89 |
| map / stable | 100,000 | lookup-hit-rank-0 | 283,781 | 283,870 | 89 | 191,182 | 191,271 | 89 |
| map / retained | 100,000 | lookup-hit-rank-1 | 190,547 | 190,636 | 89 | 98,406 | 98,495 | 89 |
| map / stable | 100,000 | lookup-hit-rank-1 | 284,128 | 284,217 | 89 | 191,529 | 191,618 | 89 |
| map / retained | 100,000 | lookup-hit-rank-12499 | 358,291 | 438,365 | 80,074 | 266,150 | 346,224 | 80,074 |
| map / stable | 100,000 | lookup-hit-rank-12499 | 291,872 | 291,946 | 74 | 199,273 | 199,347 | 74 |
| map / stable | 100,000 | lookup-hit-rank-24999 | 293,308 | 293,382 | 74 | 200,709 | 200,783 | 74 |
| map / stable | 100,000 | lookup-hit-rank-49999 | 286,416 | 286,490 | 74 | 193,817 | 193,891 | 74 |
| map / stable | 100,000 | lookup-hit-rank-50000 | 286,763 | 286,837 | 74 | 194,164 | 194,238 | 74 |
| map / retained | 100,000 | lookup-hit-rank-74999 | 437,597 | 437,671 | 74 | 345,456 | 345,530 | 74 |
| map / stable | 100,000 | lookup-hit-rank-74999 | 291,178 | 291,252 | 74 | 198,579 | 198,653 | 74 |
| map / retained | 100,000 | lookup-hit-rank-99999 | 358,291 | 438,365 | 80,074 | 266,150 | 346,224 | 80,074 |
| map / stable | 100,000 | lookup-hit-rank-99999 | 291,872 | 291,946 | 74 | 199,273 | 199,347 | 74 |
| map / retained | 100,000 | lookup-miss-rank-12499 | 358,209 | 358,283 | 74 | 266,068 | 266,142 | 74 |
| map / stable | 100,000 | lookup-miss-rank-12499 | 291,686 | 291,760 | 74 | 199,087 | 199,161 | 74 |
| map / retained | 100,000 | lookup-miss-rank-49999 | 352,753 | 352,827 | 74 | 260,612 | 260,686 | 74 |
| map / stable | 100,000 | lookup-miss-rank-49999 | 286,230 | 286,304 | 74 | 193,631 | 193,705 | 74 |
| map / retained | 100,000 | lookup-miss-rank-74999 | 357,515 | 357,589 | 74 | 265,374 | 265,448 | 74 |
| map / stable | 100,000 | lookup-miss-rank-74999 | 290,992 | 291,066 | 74 | 198,393 | 198,467 | 74 |
| map / retained | 100,000 | lookup-miss-rank-99999 | 357,867 | 357,941 | 74 | 265,726 | 265,800 | 74 |
| map / stable | 100,000 | lookup-miss-rank-99999 | 291,344 | 291,418 | 74 | 198,745 | 198,819 | 74 |
| map / retained | 100,000 | predicate-find-first | 201,523 | 201,612 | 89 | 109,411 | 109,500 | 89 |
| map / stable | 100,000 | predicate-find-first | 294,912 | 295,001 | 89 | 202,342 | 202,431 | 89 |
| map / retained | 100,000 | seek-entries-128-between-halves | 1,284,121 | 1,284,375 | 254 | 1,191,879 | 1,192,133 | 254 |
| map / stable | 100,000 | seek-entries-128-between-halves | 421,686 | 421,940 | 254 | 328,986 | 329,240 | 254 |
| map / stable | 100,000 | seek-entries-128-interior-gap | 431,134 | 431,388 | 254 | 338,434 | 338,688 | 254 |
| map / retained | 100,000 | seek-entries-128-near-end | 371,402 | 451,476 | 80,074 | 279,160 | 359,234 | 80,074 |
| map / stable | 100,000 | seek-entries-128-near-end | 304,791 | 304,865 | 74 | 212,091 | 212,165 | 74 |
| map / retained | 100,000 | seek-entries-128-past-end | 363,442 | 363,516 | 74 | 271,200 | 271,274 | 74 |
| map / stable | 100,000 | seek-entries-128-past-end | 296,919 | 296,993 | 74 | 204,219 | 204,293 | 74 |
| map / stable | 100,000 | seek-entries-128-quarter | 421,387 | 421,611 | 224 | 328,687 | 328,911 | 224 |
| map / retained | 100,000 | seek-entries-128-three-quarter | 1,291,132 | 1,291,386 | 254 | 1,198,890 | 1,199,144 | 254 |
| map / stable | 100,000 | seek-entries-128-three-quarter | 428,697 | 428,951 | 254 | 335,997 | 336,251 | 254 |
| map / stable | 100,000 | seek-entries-32-between-halves | 332,649 | 332,783 | 134 | 240,088 | 240,222 | 134 |
| map / stable | 100,000 | seek-entries-32-interior-gap | 339,802 | 339,936 | 134 | 247,241 | 247,375 | 134 |
| map / retained | 100,000 | seek-entries-32-near-end | 371,377 | 451,451 | 80,074 | 279,274 | 359,348 | 80,074 |
| map / stable | 100,000 | seek-entries-32-near-end | 304,766 | 304,840 | 74 | 212,205 | 212,279 | 74 |
| map / retained | 100,000 | seek-entries-32-past-end | 363,417 | 363,491 | 74 | 271,314 | 271,388 | 74 |
| map / stable | 100,000 | seek-entries-32-past-end | 296,894 | 296,968 | 74 | 204,333 | 204,407 | 74 |
| map / stable | 100,000 | seek-entries-32-quarter | 340,062 | 340,196 | 134 | 247,501 | 247,635 | 134 |
| map / retained | 100,000 | seek-entries-32-three-quarter | 801,973 | 802,107 | 134 | 709,870 | 710,004 | 134 |
| map / stable | 100,000 | seek-entries-32-three-quarter | 336,754 | 336,888 | 134 | 244,193 | 244,327 | 134 |
| map / retained | 100,000 | seek-keys-128-between-halves | 921,388 | 921,642 | 254 | 829,285 | 829,539 | 254 |
| map / stable | 100,000 | seek-keys-128-between-halves | 379,569 | 379,823 | 254 | 287,008 | 287,262 | 254 |
| map / stable | 100,000 | seek-keys-128-interior-gap | 387,955 | 388,209 | 254 | 295,394 | 295,648 | 254 |
| map / retained | 100,000 | seek-keys-128-near-end | 364,941 | 365,015 | 74 | 272,838 | 272,912 | 74 |
| map / stable | 100,000 | seek-keys-128-near-end | 298,418 | 298,492 | 74 | 205,857 | 205,931 | 74 |
| map / retained | 100,000 | seek-keys-128-past-end | 363,298 | 363,372 | 74 | 271,195 | 271,269 | 74 |
| map / stable | 100,000 | seek-keys-128-past-end | 296,775 | 296,849 | 74 | 204,214 | 204,288 | 74 |
| map / stable | 100,000 | seek-keys-128-quarter | 379,619 | 379,843 | 224 | 287,058 | 287,282 | 224 |
| map / retained | 100,000 | seek-keys-128-three-quarter | 846,822 | 927,076 | 80,254 | 754,719 | 834,973 | 80,254 |
| map / stable | 100,000 | seek-keys-128-three-quarter | 385,003 | 385,257 | 254 | 292,442 | 292,696 | 254 |
| map / retained | 100,000 | seek-keys-32-between-halves | 543,912 | 544,046 | 134 | 451,809 | 451,943 | 134 |
| map / stable | 100,000 | seek-keys-32-between-halves | 318,957 | 319,091 | 134 | 226,396 | 226,530 | 134 |
| map / retained | 100,000 | seek-keys-32-interior-gap | 551,424 | 551,558 | 134 | 459,321 | 459,455 | 134 |
| map / stable | 100,000 | seek-keys-32-interior-gap | 326,469 | 326,603 | 134 | 233,908 | 234,042 | 134 |
| map / retained | 100,000 | seek-keys-32-near-end | 364,957 | 365,031 | 74 | 272,854 | 272,928 | 74 |
| map / stable | 100,000 | seek-keys-32-near-end | 298,434 | 298,508 | 74 | 205,873 | 205,947 | 74 |
| map / retained | 100,000 | seek-keys-32-past-end | 363,314 | 363,388 | 74 | 271,211 | 271,285 | 74 |
| map / stable | 100,000 | seek-keys-32-past-end | 296,791 | 296,865 | 74 | 204,230 | 204,304 | 74 |
| map / retained | 100,000 | seek-keys-32-quarter | 551,367 | 551,501 | 134 | 459,264 | 459,398 | 134 |
| map / stable | 100,000 | seek-keys-32-quarter | 326,412 | 326,546 | 134 | 233,851 | 233,985 | 134 |
| map / retained | 100,000 | seek-keys-32-three-quarter | 547,633 | 547,767 | 134 | 455,530 | 455,664 | 134 |
| map / stable | 100,000 | seek-keys-32-three-quarter | 322,678 | 322,812 | 134 | 230,117 | 230,251 | 134 |

## All gate regressions against baseline in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100 | all_false_first | 124,342 | 124,390 | 48 | 32,023 | 32,071 | 48 |
| map / stable | 100 | all_false_first | 214,005 | 214,053 | 48 | 121,228 | 121,276 | 48 |
| map / retained | 100 | all_true_full | 198,860 | 199,028 | 168 | 106,541 | 106,709 | 168 |
| map / stable | 100 | all_true_full | 291,307 | 291,475 | 168 | 198,530 | 198,698 | 168 |
| map / retained | 100 | any_first | 124,369 | 124,417 | 48 | 32,050 | 32,098 | 48 |
| map / stable | 100 | any_first | 214,032 | 214,080 | 48 | 121,255 | 121,303 | 48 |
| map / retained | 100 | any_miss_full | 199,779 | 199,947 | 168 | 107,460 | 107,628 | 168 |
| map / stable | 100 | any_miss_full | 292,226 | 292,394 | 168 | 199,449 | 199,617 | 168 |
| map / retained | 100 | collect_seek75_page32 | 150,267 | 150,330 | 63 | 57,948 | 58,011 | 63 |
| map / stable | 100 | collect_seek75_page32 | 240,626 | 240,689 | 63 | 147,849 | 147,912 | 63 |
| map / retained | 100 | contains_key_hit | 110,097 | 110,130 | 33 | 17,778 | 17,811 | 33 |
| map / stable | 100 | contains_key_hit | 200,086 | 200,119 | 33 | 107,309 | 107,342 | 33 |
| map / retained | 100 | contains_key_miss | 113,148 | 113,181 | 33 | 20,829 | 20,862 | 33 |
| map / stable | 100 | contains_key_miss | 203,137 | 203,170 | 33 | 110,360 | 110,393 | 33 |
| map / retained | 100 | cursor_keys_seek75_page32 | 134,400 | 134,463 | 63 | 42,081 | 42,144 | 63 |
| map / stable | 100 | cursor_keys_seek75_page32 | 224,939 | 225,002 | 63 | 132,162 | 132,225 | 63 |
| map / retained | 100 | cursor_values_seek75_page32 | 144,119 | 144,182 | 63 | 51,800 | 51,863 | 63 |
| map / stable | 100 | cursor_values_seek75_page32 | 234,482 | 234,545 | 63 | 141,705 | 141,768 | 63 |
| map / retained | 100 | edit_hit_single | 223,106 | 223,169 | 63 | 127,620 | 127,683 | 63 |
| map / stable | 100 | edit_hit_single | 392,768 | 392,831 | 63 | 296,835 | 296,898 | 63 |
| map / retained | 100 | edit_miss_single | 126,061 | 126,096 | 35 | 30,575 | 30,610 | 35 |
| map / stable | 100 | edit_miss_single | 215,805 | 215,840 | 35 | 119,872 | 119,907 | 35 |
| map / retained | 100 | extend_existing32 | 1,373,985 | 1,375,994 | 2,009 | 1,278,499 | 1,280,508 | 2,009 |
| map / stable | 100 | extend_existing32 | 1,758,652 | 1,760,661 | 2,009 | 1,662,719 | 1,664,728 | 2,009 |
| map / retained | 100 | extend_mixed32 | 1,382,270 | 1,384,069 | 1,799 | 1,286,784 | 1,288,583 | 1,799 |
| map / stable | 100 | extend_mixed32 | 1,766,937 | 1,768,736 | 1,799 | 1,671,004 | 1,672,803 | 1,799 |
| map / retained | 100 | filter_map_half | 2,640,781 | 2,641,314 | 533 | 2,543,396 | 2,543,922 | 526 |
| map / stable | 100 | filter_map_half | 2,759,510 | 2,762,151 | 2,641 | 2,661,678 | 2,664,312 | 2,634 |
| map / retained | 100 | find_first | 124,359 | 124,407 | 48 | 32,040 | 32,088 | 48 |
| map / stable | 100 | find_first | 214,022 | 214,070 | 48 | 121,245 | 121,293 | 48 |
| map / retained | 100 | find_last | 199,515 | 199,683 | 168 | 107,196 | 107,364 | 168 |
| map / stable | 100 | find_last | 291,962 | 292,130 | 168 | 199,185 | 199,353 | 168 |
| map / retained | 100 | find_middle | 159,428 | 159,536 | 108 | 67,109 | 67,217 | 108 |
| map / stable | 100 | find_middle | 250,483 | 250,591 | 108 | 157,706 | 157,814 | 108 |
| map / retained | 100 | find_miss_full | 199,662 | 199,830 | 168 | 107,343 | 107,511 | 168 |
| map / stable | 100 | find_miss_full | 292,109 | 292,277 | 168 | 199,332 | 199,500 | 168 |
| map / retained | 100 | first | 124,859 | 124,907 | 48 | 32,540 | 32,588 | 48 |
| map / stable | 100 | first | 214,522 | 214,570 | 48 | 121,745 | 121,793 | 48 |
| map / retained | 100 | fold | 207,686 | 207,854 | 168 | 115,367 | 115,535 | 168 |
| map / stable | 100 | fold | 300,133 | 300,301 | 168 | 207,356 | 207,524 | 168 |
| map / retained | 100 | for_each | 199,846 | 200,014 | 168 | 107,527 | 107,695 | 168 |
| map / stable | 100 | for_each | 292,293 | 292,461 | 168 | 199,516 | 199,684 | 168 |
| map / retained | 100 | get_hit_batch32 | 349,255 | 350,199 | 944 | 256,936 | 257,880 | 944 |
| map / stable | 100 | get_hit_batch32 | 684,293 | 685,237 | 944 | 591,516 | 592,460 | 944 |
| map / retained | 100 | get_hit_single | 110,553 | 110,586 | 33 | 18,234 | 18,267 | 33 |
| map / stable | 100 | get_hit_single | 200,412 | 200,445 | 33 | 107,635 | 107,668 | 33 |
| map / retained | 100 | get_key_value_hit | 110,393 | 110,428 | 35 | 18,074 | 18,109 | 35 |
| map / stable | 100 | get_key_value_hit | 200,486 | 200,521 | 35 | 107,709 | 107,744 | 35 |
| map / retained | 100 | get_key_value_miss | 113,068 | 113,103 | 35 | 20,749 | 20,784 | 35 |
| map / stable | 100 | get_key_value_miss | 203,057 | 203,092 | 35 | 110,280 | 110,315 | 35 |
| map / retained | 100 | get_miss_single | 113,211 | 113,244 | 33 | 20,892 | 20,925 | 33 |
| map / stable | 100 | get_miss_single | 202,966 | 202,999 | 33 | 110,189 | 110,222 | 33 |
| map / retained | 100 | insert_existing_single | 218,739 | 218,802 | 63 | 123,253 | 123,316 | 63 |
| map / stable | 100 | insert_existing_single | 388,297 | 388,360 | 63 | 292,364 | 292,427 | 63 |
| map / retained | 100 | insert_new_single | 222,279 | 222,342 | 63 | 126,793 | 126,856 | 63 |
| map / stable | 100 | insert_new_single | 391,837 | 391,900 | 63 | 295,904 | 295,967 | 63 |
| map / retained | 100 | is_empty | 104,532 | 104,539 | 7 | 12,213 | 12,220 | 7 |
| map / stable | 100 | is_empty | 185,583 | 185,590 | 7 | 92,925 | 92,932 | 7 |
| map / retained | 100 | iter_from_seek75_page32 | 144,286 | 144,349 | 63 | 51,967 | 52,030 | 63 |
| map / stable | 100 | iter_from_seek75_page32 | 234,649 | 234,712 | 63 | 141,872 | 141,935 | 63 |
| map / retained | 100 | iter_full | 201,604 | 201,772 | 168 | 109,285 | 109,453 | 168 |
| map / stable | 100 | iter_full | 294,051 | 294,219 | 168 | 201,274 | 201,442 | 168 |
| map / retained | 100 | iter_prefix32 | 144,358 | 144,436 | 78 | 52,039 | 52,117 | 78 |
| map / stable | 100 | iter_prefix32 | 234,717 | 234,795 | 78 | 141,940 | 142,018 | 78 |
| map / retained | 100 | iter_rev_from_seek75_page32 | 150,955 | 151,014 | 59 | 58,636 | 58,695 | 59 |
| map / stable | 100 | iter_rev_from_seek75_page32 | 241,318 | 241,377 | 59 | 148,541 | 148,600 | 59 |
| map / retained | 100 | iter_rev_full | 212,200 | 212,352 | 152 | 119,881 | 120,033 | 152 |
| map / stable | 100 | iter_rev_full | 304,647 | 304,799 | 152 | 211,870 | 212,022 | 152 |
| map / retained | 100 | iter_rev_prefix32 | 155,220 | 155,279 | 59 | 62,901 | 62,960 | 59 |
| map / stable | 100 | iter_rev_prefix32 | 245,579 | 245,638 | 59 | 152,802 | 152,861 | 59 |
| map / retained | 100 | keys_full | 168,851 | 169,019 | 168 | 76,532 | 76,700 | 168 |
| map / stable | 100 | keys_full | 261,738 | 261,906 | 168 | 168,961 | 169,129 | 168 |
| map / retained | 100 | keys_prefix32 | 132,461 | 132,539 | 78 | 40,142 | 40,220 | 78 |
| map / stable | 100 | keys_prefix32 | 222,996 | 223,074 | 78 | 130,219 | 130,297 | 78 |
| map / retained | 100 | keys_range_rev_seek75_page32 | 141,683 | 141,742 | 59 | 49,364 | 49,423 | 59 |
| map / stable | 100 | keys_range_rev_seek75_page32 | 232,456 | 232,515 | 59 | 139,679 | 139,738 | 59 |
| map / retained | 100 | keys_range_seek75_page32 | 135,485 | 135,548 | 63 | 43,166 | 43,229 | 63 |
| map / stable | 100 | keys_range_seek75_page32 | 226,258 | 226,321 | 63 | 133,481 | 133,544 | 63 |
| map / retained | 100 | keys_rev_full | 177,607 | 177,759 | 152 | 85,288 | 85,440 | 152 |
| map / stable | 100 | keys_rev_full | 270,494 | 270,646 | 152 | 177,717 | 177,869 | 152 |
| map / retained | 100 | keys_rev_prefix32 | 141,565 | 141,624 | 59 | 49,246 | 49,305 | 59 |
| map / stable | 100 | keys_rev_prefix32 | 232,100 | 232,159 | 59 | 139,323 | 139,382 | 59 |
| map / retained | 100 | keys_try_next_seek75_page32 | 135,429 | 135,492 | 63 | 43,110 | 43,173 | 63 |
| map / stable | 100 | keys_try_next_seek75_page32 | 225,968 | 226,031 | 63 | 133,191 | 133,254 | 63 |
| map / retained | 100 | last | 130,728 | 130,761 | 33 | 38,409 | 38,442 | 33 |
| map / stable | 100 | last | 220,583 | 220,616 | 33 | 127,806 | 127,839 | 33 |
| map / retained | 100 | len | 104,530 | 104,537 | 7 | 12,211 | 12,218 | 7 |
| map / stable | 100 | len | 185,581 | 185,588 | 7 | 92,923 | 92,930 | 7 |
| map / retained | 100 | new | 258,897 | 258,988 | 91 | 161,539 | 161,630 | 91 |
| map / stable | 100 | new | 416,447 | 417,991 | 1,544 | 318,645 | 320,189 | 1,544 |
| map / retained | 100 | pop_first | 228,992 | 229,085 | 93 | 133,506 | 133,599 | 93 |
| map / stable | 100 | pop_first | 398,747 | 398,840 | 93 | 302,814 | 302,907 | 93 |
| map / retained | 100 | pop_last | 221,324 | 221,387 | 63 | 125,838 | 125,901 | 63 |
| map / stable | 100 | pop_last | 391,075 | 391,138 | 63 | 295,142 | 295,205 | 63 |
| map / retained | 100 | put_existing_single | 218,044 | 218,107 | 63 | 122,558 | 122,621 | 63 |
| map / stable | 100 | put_existing_single | 387,602 | 387,665 | 63 | 291,669 | 291,732 | 63 |
| map / retained | 100 | put_new_single | 221,584 | 221,647 | 63 | 126,098 | 126,161 | 63 |
| map / stable | 100 | put_new_single | 391,142 | 391,205 | 63 | 295,209 | 295,272 | 63 |
| map / retained | 100 | range_rev_seek75_page32 | 156,041 | 156,100 | 59 | 63,722 | 63,781 | 59 |
| map / stable | 100 | range_rev_seek75_page32 | 250,236 | 250,295 | 59 | 157,459 | 157,518 | 59 |
| map / retained | 100 | range_seek75_page32 | 149,115 | 149,178 | 63 | 56,796 | 56,859 | 63 |
| map / stable | 100 | range_seek75_page32 | 243,076 | 243,139 | 63 | 150,299 | 150,362 | 63 |
| map / retained | 100 | read_keys_rev_seek75_page32 | 141,952 | 142,011 | 59 | 49,633 | 49,692 | 59 |
| map / stable | 100 | read_keys_rev_seek75_page32 | 232,725 | 232,784 | 59 | 139,948 | 140,007 | 59 |
| map / retained | 100 | read_keys_seek75_page32 | 135,255 | 135,318 | 63 | 42,936 | 42,999 | 63 |
| map / stable | 100 | read_keys_seek75_page32 | 226,028 | 226,091 | 63 | 133,251 | 133,314 | 63 |
| map / retained | 100 | read_page_rev_seek75_page32 | 154,907 | 154,966 | 59 | 62,588 | 62,647 | 59 |
| map / stable | 100 | read_page_rev_seek75_page32 | 249,102 | 249,161 | 59 | 156,325 | 156,384 | 59 |
| map / retained | 100 | read_page_seek75_page32 | 148,156 | 148,219 | 63 | 55,837 | 55,900 | 63 |
| map / stable | 100 | read_page_seek75_page32 | 242,351 | 242,414 | 63 | 149,574 | 149,637 | 63 |
| map / retained | 100 | remove_hit_single | 309,176 | 309,566 | 390 | 213,690 | 214,080 | 390 |
| map / stable | 100 | remove_hit_single | 485,924 | 486,314 | 390 | 389,991 | 390,381 | 390 |
| map / retained | 100 | remove_miss_single | 126,026 | 126,061 | 35 | 30,540 | 30,575 | 35 |
| map / stable | 100 | remove_miss_single | 215,770 | 215,805 | 35 | 119,837 | 119,872 | 35 |
| map / retained | 100 | replace_hit_single | 223,063 | 223,126 | 63 | 127,577 | 127,640 | 63 |
| map / stable | 100 | replace_hit_single | 392,725 | 392,788 | 63 | 296,792 | 296,855 | 63 |
| map / retained | 100 | replace_miss_single | 126,010 | 126,045 | 35 | 30,524 | 30,559 | 35 |
| map / stable | 100 | replace_miss_single | 215,754 | 215,789 | 35 | 119,821 | 119,856 | 35 |
| map / retained | 100 | reverse_cursor_keys_seek75_page32 | 138,598 | 138,657 | 59 | 46,279 | 46,338 | 59 |
| map / stable | 100 | reverse_cursor_keys_seek75_page32 | 229,137 | 229,196 | 59 | 136,360 | 136,419 | 59 |
| map / retained | 100 | reverse_cursor_values_seek75_page32 | 150,723 | 150,782 | 59 | 58,404 | 58,463 | 59 |
| map / stable | 100 | reverse_cursor_values_seek75_page32 | 241,086 | 241,145 | 59 | 148,309 | 148,368 | 59 |
| map / retained | 100 | reverse_keys_try_next_seek75_page32 | 138,112 | 138,171 | 59 | 45,793 | 45,852 | 59 |
| map / stable | 100 | reverse_keys_try_next_seek75_page32 | 228,651 | 228,710 | 59 | 135,874 | 135,933 | 59 |
| map / retained | 100 | reverse_try_next_key_seek75_page32 | 138,102 | 138,161 | 59 | 45,783 | 45,842 | 59 |
| map / stable | 100 | reverse_try_next_key_seek75_page32 | 228,641 | 228,700 | 59 | 135,864 | 135,923 | 59 |
| map / retained | 100 | reverse_try_next_seek75_page32 | 149,835 | 149,894 | 59 | 57,516 | 57,575 | 59 |
| map / stable | 100 | reverse_try_next_seek75_page32 | 240,198 | 240,257 | 59 | 147,421 | 147,480 | 59 |
| map / retained | 100 | reverse_values_try_next_seek75_page32 | 149,694 | 149,753 | 59 | 57,375 | 57,434 | 59 |
| map / stable | 100 | reverse_values_try_next_seek75_page32 | 240,057 | 240,116 | 59 | 147,280 | 147,339 | 59 |
| map / retained | 100 | storage | 103,045 | 103,052 | 7 | 10,726 | 10,733 | 7 |
| map / stable | 100 | storage | 184,096 | 184,103 | 7 | 91,438 | 91,445 | 7 |
| map / retained | 100 | swap_existing_single | 219,160 | 219,223 | 63 | 123,674 | 123,737 | 63 |
| map / stable | 100 | swap_existing_single | 388,822 | 388,885 | 63 | 292,889 | 292,952 | 63 |
| map / retained | 100 | swap_new_single | 222,301 | 222,364 | 63 | 126,815 | 126,878 | 63 |
| map / stable | 100 | swap_new_single | 391,859 | 391,922 | 63 | 295,926 | 295,989 | 63 |
| map / retained | 100 | take_entry_hit_single | 309,618 | 310,008 | 390 | 214,132 | 214,522 | 390 |
| map / stable | 100 | take_entry_hit_single | 487,384 | 487,774 | 390 | 391,451 | 391,841 | 390 |
| map / retained | 100 | take_entry_miss_single | 126,024 | 126,059 | 35 | 30,538 | 30,573 | 35 |
| map / stable | 100 | take_entry_miss_single | 216,002 | 216,037 | 35 | 120,069 | 120,104 | 35 |
| map / retained | 100 | take_hit_single | 309,584 | 309,974 | 390 | 214,098 | 214,488 | 390 |
| map / stable | 100 | take_hit_single | 487,116 | 487,506 | 390 | 391,183 | 391,573 | 390 |
| map / retained | 100 | take_miss_single | 126,033 | 126,068 | 35 | 30,547 | 30,582 | 35 |
| map / stable | 100 | take_miss_single | 215,777 | 215,812 | 35 | 119,844 | 119,879 | 35 |
| map / retained | 100 | try_fold_full | 299,752 | 299,920 | 168 | 207,433 | 207,601 | 168 |
| map / stable | 100 | try_fold_full | 392,199 | 392,367 | 168 | 299,422 | 299,590 | 168 |
| map / retained | 100 | try_fold_prefix32 | 176,002 | 176,080 | 78 | 83,683 | 83,761 | 78 |
| map / stable | 100 | try_fold_prefix32 | 266,361 | 266,439 | 78 | 173,584 | 173,662 | 78 |
| map / retained | 100 | try_next_key_seek75_page32 | 133,921 | 133,984 | 63 | 41,602 | 41,665 | 63 |
| map / stable | 100 | try_next_key_seek75_page32 | 224,460 | 224,523 | 63 | 131,683 | 131,746 | 63 |
| map / retained | 100 | try_next_seek75_page32 | 143,793 | 143,856 | 63 | 51,474 | 51,537 | 63 |
| map / stable | 100 | try_next_seek75_page32 | 234,152 | 234,215 | 63 | 141,375 | 141,438 | 63 |
| map / retained | 100 | upsert_existing_single | 223,114 | 223,177 | 63 | 127,628 | 127,691 | 63 |
| map / stable | 100 | upsert_existing_single | 392,776 | 392,839 | 63 | 296,843 | 296,906 | 63 |
| map / retained | 100 | upsert_new_single | 240,797 | 240,888 | 91 | 145,311 | 145,402 | 91 |
| map / stable | 100 | upsert_new_single | 417,480 | 417,571 | 91 | 321,547 | 321,638 | 91 |
| map / retained | 100 | values_full | 200,670 | 200,838 | 168 | 108,351 | 108,519 | 168 |
| map / stable | 100 | values_full | 293,117 | 293,285 | 168 | 200,340 | 200,508 | 168 |
| map / retained | 100 | values_prefix32 | 143,764 | 143,842 | 78 | 51,445 | 51,523 | 78 |
| map / stable | 100 | values_prefix32 | 234,123 | 234,201 | 78 | 141,346 | 141,424 | 78 |
| map / retained | 100 | values_try_next_seek75_page32 | 143,646 | 143,709 | 63 | 51,327 | 51,390 | 63 |
| map / stable | 100 | values_try_next_seek75_page32 | 234,009 | 234,072 | 63 | 141,232 | 141,295 | 63 |
| map / retained | 10,000 | all_false_first | 203,683 | 203,772 | 89 | 111,364 | 111,453 | 89 |
| map / stable | 10,000 | all_false_first | 296,838 | 296,927 | 89 | 204,061 | 204,150 | 89 |
| map / retained | 10,000 | any_first | 203,710 | 203,799 | 89 | 111,391 | 111,480 | 89 |
| map / stable | 10,000 | any_first | 296,865 | 296,954 | 89 | 204,088 | 204,177 | 89 |
| map / stable | 10,000 | collect_seek75_page32 | 337,043 | 337,177 | 134 | 244,266 | 244,400 | 134 |
| map / retained | 10,000 | contains_key_hit | 354,972 | 355,046 | 74 | 262,657 | 262,731 | 74 |
| map / stable | 10,000 | contains_key_hit | 288,215 | 288,289 | 74 | 195,442 | 195,516 | 74 |
| map / retained | 10,000 | contains_key_miss | 352,519 | 352,593 | 74 | 260,204 | 260,278 | 74 |
| map / stable | 10,000 | contains_key_miss | 285,762 | 285,836 | 74 | 192,989 | 193,063 | 74 |
| map / stable | 10,000 | cursor_keys_seek75_page32 | 317,946 | 318,080 | 134 | 225,169 | 225,303 | 134 |
| map / stable | 10,000 | cursor_values_seek75_page32 | 330,759 | 330,893 | 134 | 237,982 | 238,116 | 134 |
| map / retained | 10,000 | edit_hit_single | 704,329 | 704,435 | 106 | 608,843 | 608,949 | 106 |
| map / retained | 10,000 | edit_miss_single | 369,957 | 370,035 | 78 | 274,471 | 274,549 | 78 |
| map / stable | 10,000 | edit_miss_single | 303,189 | 303,267 | 78 | 207,256 | 207,334 | 78 |
| map / stable | 10,000 | extend_mixed32 | 2,577,826 | 2,581,001 | 3,175 | 2,481,893 | 2,485,068 | 3,175 |
| map / retained | 10,000 | find_first | 203,700 | 203,789 | 89 | 111,381 | 111,470 | 89 |
| map / stable | 10,000 | find_first | 296,855 | 296,944 | 89 | 204,078 | 204,167 | 89 |
| map / retained | 10,000 | first | 204,200 | 204,289 | 89 | 111,881 | 111,970 | 89 |
| map / stable | 10,000 | first | 297,355 | 297,444 | 89 | 204,578 | 204,667 | 89 |
| map / retained | 10,000 | get_hit_single | 435,180 | 435,254 | 74 | 342,861 | 342,935 | 74 |
| map / stable | 10,000 | get_hit_single | 288,527 | 288,601 | 74 | 195,750 | 195,824 | 74 |
| map / retained | 10,000 | get_key_value_hit | 435,263 | 435,341 | 78 | 342,948 | 343,026 | 78 |
| map / stable | 10,000 | get_key_value_hit | 288,610 | 288,688 | 78 | 195,837 | 195,915 | 78 |
| map / retained | 10,000 | get_key_value_miss | 352,434 | 352,512 | 78 | 260,119 | 260,197 | 78 |
| map / stable | 10,000 | get_key_value_miss | 285,677 | 285,755 | 78 | 192,904 | 192,982 | 78 |
| map / retained | 10,000 | get_miss_single | 352,334 | 352,408 | 74 | 260,015 | 260,089 | 74 |
| map / stable | 10,000 | get_miss_single | 285,577 | 285,651 | 74 | 192,800 | 192,874 | 74 |
| map / retained | 10,000 | insert_existing_single | 702,199 | 702,305 | 106 | 606,713 | 606,819 | 106 |
| map / stable | 10,000 | insert_new_single | 721,859 | 721,965 | 106 | 625,926 | 626,032 | 106 |
| map / retained | 10,000 | is_empty | 104,541 | 104,548 | 7 | 12,222 | 12,229 | 7 |
| map / stable | 10,000 | is_empty | 185,596 | 185,603 | 7 | 92,947 | 92,954 | 7 |
| map / stable | 10,000 | iter_from_seek75_page32 | 330,982 | 331,116 | 134 | 238,205 | 238,339 | 134 |
| map / retained | 10,000 | iter_prefix32 | 313,489 | 313,608 | 119 | 221,170 | 221,289 | 119 |
| map / stable | 10,000 | iter_prefix32 | 327,340 | 327,459 | 119 | 234,563 | 234,682 | 119 |
| map / retained | 10,000 | iter_rev_from_seek75_page32 | 615,985 | 616,085 | 100 | 523,666 | 523,766 | 100 |
| map / stable | 10,000 | iter_rev_from_seek75_page32 | 389,836 | 389,936 | 100 | 297,059 | 297,159 | 100 |
| map / stable | 10,000 | iter_rev_prefix32 | 392,718 | 392,818 | 100 | 299,941 | 300,041 | 100 |
| map / retained | 10,000 | keys_prefix32 | 300,300 | 300,419 | 119 | 207,981 | 208,100 | 119 |
| map / stable | 10,000 | keys_prefix32 | 314,327 | 314,446 | 119 | 221,550 | 221,669 | 119 |
| map / stable | 10,000 | keys_range_rev_seek75_page32 | 385,357 | 385,483 | 126 | 292,584 | 292,710 | 126 |
| map / stable | 10,000 | keys_range_seek75_page32 | 319,311 | 319,445 | 134 | 226,538 | 226,672 | 134 |
| map / retained | 10,000 | keys_rev_prefix32 | 445,539 | 445,639 | 100 | 353,220 | 353,320 | 100 |
| map / stable | 10,000 | keys_rev_prefix32 | 379,566 | 379,666 | 100 | 286,789 | 286,889 | 100 |
| map / stable | 10,000 | keys_try_next_seek75_page32 | 319,292 | 319,426 | 134 | 226,515 | 226,649 | 134 |
| map / retained | 10,000 | last | 439,487 | 439,561 | 74 | 347,168 | 347,242 | 74 |
| map / stable | 10,000 | last | 372,834 | 372,908 | 74 | 280,057 | 280,131 | 74 |
| map / retained | 10,000 | len | 104,539 | 104,546 | 7 | 12,220 | 12,227 | 7 |
| map / stable | 10,000 | len | 185,594 | 185,601 | 7 | 92,945 | 92,952 | 7 |
| map / retained | 10,000 | new | 258,895 | 258,986 | 91 | 161,530 | 161,621 | 91 |
| map / stable | 10,000 | new | 416,670 | 418,214 | 1,544 | 318,861 | 320,405 | 1,544 |
| map / retained | 10,000 | pop_first | 306,480 | 306,616 | 136 | 210,994 | 211,130 | 136 |
| map / stable | 10,000 | pop_first | 479,723 | 479,859 | 136 | 383,790 | 383,926 | 136 |
| map / retained | 10,000 | pop_last | 543,917 | 544,023 | 106 | 448,431 | 448,537 | 106 |
| map / stable | 10,000 | pop_last | 557,160 | 557,266 | 106 | 461,227 | 461,333 | 106 |
| map / retained | 10,000 | put_existing_single | 701,504 | 701,610 | 106 | 606,018 | 606,124 | 106 |
| map / stable | 10,000 | put_new_single | 721,164 | 721,270 | 106 | 625,231 | 625,337 | 106 |
| map / stable | 10,000 | range_rev_seek75_page32 | 568,507 | 568,633 | 126 | 475,734 | 475,860 | 126 |
| map / stable | 10,000 | range_seek75_page32 | 501,594 | 501,728 | 134 | 408,817 | 408,951 | 134 |
| map / stable | 10,000 | read_keys_rev_seek75_page32 | 385,494 | 385,620 | 126 | 292,721 | 292,847 | 126 |
| map / stable | 10,000 | read_keys_seek75_page32 | 318,703 | 318,837 | 134 | 225,930 | 226,064 | 134 |
| map / stable | 10,000 | read_page_rev_seek75_page32 | 567,095 | 567,221 | 126 | 474,322 | 474,448 | 126 |
| map / stable | 10,000 | read_page_seek75_page32 | 500,262 | 500,396 | 134 | 407,489 | 407,623 | 134 |
| map / retained | 10,000 | remove_hit_single | 540,815 | 540,921 | 106 | 445,329 | 445,435 | 106 |
| map / stable | 10,000 | remove_hit_single | 553,954 | 554,060 | 106 | 458,021 | 458,127 | 106 |
| map / retained | 10,000 | remove_miss_single | 370,215 | 370,293 | 78 | 274,729 | 274,807 | 78 |
| map / stable | 10,000 | remove_miss_single | 303,447 | 303,525 | 78 | 207,514 | 207,592 | 78 |
| map / retained | 10,000 | replace_hit_single | 704,286 | 704,392 | 106 | 608,800 | 608,906 | 106 |
| map / retained | 10,000 | replace_miss_single | 369,906 | 369,984 | 78 | 274,420 | 274,498 | 78 |
| map / stable | 10,000 | replace_miss_single | 303,138 | 303,216 | 78 | 207,205 | 207,283 | 78 |
| map / retained | 10,000 | retain_budget32 | 2,679,730 | 2,685,734 | 6,004 | 2,584,244 | 2,590,248 | 6,004 |
| map / stable | 10,000 | retain_budget32 | 3,098,943 | 3,104,947 | 6,004 | 3,003,010 | 3,009,014 | 6,004 |
| map / retained | 10,000 | reverse_cursor_keys_seek75_page32 | 442,784 | 442,884 | 100 | 350,465 | 350,565 | 100 |
| map / stable | 10,000 | reverse_cursor_keys_seek75_page32 | 376,811 | 376,911 | 100 | 284,034 | 284,134 | 100 |
| map / retained | 10,000 | reverse_cursor_values_seek75_page32 | 616,402 | 616,502 | 100 | 524,083 | 524,183 | 100 |
| map / stable | 10,000 | reverse_cursor_values_seek75_page32 | 390,253 | 390,353 | 100 | 297,476 | 297,576 | 100 |
| map / retained | 10,000 | reverse_keys_try_next_seek75_page32 | 442,298 | 442,398 | 100 | 349,979 | 350,079 | 100 |
| map / stable | 10,000 | reverse_keys_try_next_seek75_page32 | 376,325 | 376,425 | 100 | 283,548 | 283,648 | 100 |
| map / retained | 10,000 | reverse_try_next_key_seek75_page32 | 442,288 | 442,388 | 100 | 349,969 | 350,069 | 100 |
| map / stable | 10,000 | reverse_try_next_key_seek75_page32 | 376,315 | 376,415 | 100 | 283,538 | 283,638 | 100 |
| map / retained | 10,000 | reverse_try_next_seek75_page32 | 614,865 | 614,965 | 100 | 522,546 | 522,646 | 100 |
| map / stable | 10,000 | reverse_try_next_seek75_page32 | 388,716 | 388,816 | 100 | 295,939 | 296,039 | 100 |
| map / retained | 10,000 | reverse_values_try_next_seek75_page32 | 615,373 | 615,473 | 100 | 523,054 | 523,154 | 100 |
| map / stable | 10,000 | reverse_values_try_next_seek75_page32 | 389,224 | 389,324 | 100 | 296,447 | 296,547 | 100 |
| map / retained | 10,000 | storage | 103,045 | 103,052 | 7 | 10,726 | 10,733 | 7 |
| map / stable | 10,000 | storage | 184,100 | 184,107 | 7 | 91,451 | 91,458 | 7 |
| map / retained | 10,000 | swap_existing_single | 702,621 | 702,727 | 106 | 607,135 | 607,241 | 106 |
| map / stable | 10,000 | swap_new_single | 721,882 | 721,988 | 106 | 625,949 | 626,055 | 106 |
| map / retained | 10,000 | take_entry_hit_single | 621,244 | 621,350 | 106 | 525,758 | 525,864 | 106 |
| map / stable | 10,000 | take_entry_hit_single | 554,487 | 554,593 | 106 | 458,554 | 458,660 | 106 |
| map / retained | 10,000 | take_entry_miss_single | 370,223 | 370,301 | 78 | 274,737 | 274,815 | 78 |
| map / stable | 10,000 | take_entry_miss_single | 303,455 | 303,533 | 78 | 207,522 | 207,600 | 78 |
| map / retained | 10,000 | take_hit_single | 621,224 | 621,330 | 106 | 525,738 | 525,844 | 106 |
| map / stable | 10,000 | take_hit_single | 554,467 | 554,573 | 106 | 458,534 | 458,640 | 106 |
| map / retained | 10,000 | take_miss_single | 370,223 | 370,301 | 78 | 274,737 | 274,815 | 78 |
| map / stable | 10,000 | take_miss_single | 303,455 | 303,533 | 78 | 207,522 | 207,600 | 78 |
| map / retained | 10,000 | try_fold_prefix32 | 345,133 | 345,252 | 119 | 252,814 | 252,933 | 119 |
| map / stable | 10,000 | try_fold_prefix32 | 358,984 | 359,103 | 119 | 266,207 | 266,326 | 119 |
| map / stable | 10,000 | try_next_key_seek75_page32 | 317,438 | 317,572 | 134 | 224,661 | 224,795 | 134 |
| map / stable | 10,000 | try_next_seek75_page32 | 330,206 | 330,340 | 134 | 237,429 | 237,563 | 134 |
| map / retained | 10,000 | upsert_existing_single | 704,337 | 704,443 | 106 | 608,851 | 608,957 | 106 |
| map / stable | 10,000 | upsert_new_single | 835,111 | 835,288 | 177 | 739,178 | 739,355 | 177 |
| map / retained | 10,000 | values_prefix32 | 312,895 | 313,014 | 119 | 220,576 | 220,695 | 119 |
| map / stable | 10,000 | values_prefix32 | 326,746 | 326,865 | 119 | 233,969 | 234,088 | 119 |
| map / stable | 10,000 | values_try_next_seek75_page32 | 330,269 | 330,403 | 134 | 237,492 | 237,626 | 134 |
| map / retained | 100,000 | all_false_first | 202,513 | 202,602 | 89 | 110,194 | 110,283 | 89 |
| map / stable | 100,000 | all_false_first | 295,668 | 295,757 | 89 | 202,891 | 202,980 | 89 |
| map / retained | 100,000 | any_first | 202,540 | 202,629 | 89 | 110,221 | 110,310 | 89 |
| map / stable | 100,000 | any_first | 295,695 | 295,784 | 89 | 202,918 | 203,007 | 89 |
| map / retained | 100,000 | collect_seek75_page32 | 808,011 | 808,145 | 134 | 715,692 | 715,826 | 134 |
| map / stable | 100,000 | collect_seek75_page32 | 342,558 | 342,692 | 134 | 249,781 | 249,915 | 134 |
| map / retained | 100,000 | contains_key_hit | 361,015 | 361,089 | 74 | 268,700 | 268,774 | 74 |
| map / stable | 100,000 | contains_key_hit | 294,258 | 294,332 | 74 | 201,485 | 201,559 | 74 |
| map / retained | 100,000 | contains_key_miss | 354,099 | 354,173 | 74 | 261,784 | 261,858 | 74 |
| map / stable | 100,000 | contains_key_miss | 287,342 | 287,416 | 74 | 194,569 | 194,643 | 74 |
| map / retained | 100,000 | cursor_keys_seek75_page32 | 547,729 | 547,863 | 134 | 455,410 | 455,544 | 134 |
| map / stable | 100,000 | cursor_keys_seek75_page32 | 322,540 | 322,674 | 134 | 229,763 | 229,897 | 134 |
| map / retained | 100,000 | cursor_values_seek75_page32 | 800,930 | 801,064 | 134 | 708,611 | 708,745 | 134 |
| map / stable | 100,000 | cursor_values_seek75_page32 | 335,477 | 335,611 | 134 | 242,700 | 242,834 | 134 |
| map / stable | 100,000 | edit_hit_single | 732,559 | 732,665 | 106 | 636,626 | 636,732 | 106 |
| map / retained | 100,000 | edit_miss_single | 366,960 | 367,038 | 78 | 271,474 | 271,552 | 78 |
| map / stable | 100,000 | edit_miss_single | 300,192 | 300,270 | 78 | 204,259 | 204,337 | 78 |
| map / stable | 100,000 | extend_mixed32 | 2,727,133 | 2,730,308 | 3,175 | 2,631,200 | 2,634,375 | 3,175 |
| map / stable | 100,000 | extend_new32 | 3,569,493 | 3,650,607 | 81,114 | 3,473,560 | 3,554,674 | 81,114 |
| map / retained | 100,000 | find_first | 202,530 | 202,619 | 89 | 110,211 | 110,300 | 89 |
| map / stable | 100,000 | find_first | 295,685 | 295,774 | 89 | 202,908 | 202,997 | 89 |
| map / retained | 100,000 | first | 203,030 | 203,119 | 89 | 110,711 | 110,800 | 89 |
| map / stable | 100,000 | first | 296,185 | 296,274 | 89 | 203,408 | 203,497 | 89 |
| map / stable | 100,000 | get_hit_single | 294,570 | 294,644 | 74 | 201,793 | 201,867 | 74 |
| map / stable | 100,000 | get_key_value_hit | 294,653 | 294,731 | 78 | 201,880 | 201,958 | 78 |
| map / retained | 100,000 | get_key_value_miss | 354,014 | 354,092 | 78 | 261,699 | 261,777 | 78 |
| map / stable | 100,000 | get_key_value_miss | 287,257 | 287,335 | 78 | 194,484 | 194,562 | 78 |
| map / retained | 100,000 | get_miss_single | 353,914 | 353,988 | 74 | 261,595 | 261,669 | 74 |
| map / stable | 100,000 | get_miss_single | 287,157 | 287,231 | 74 | 194,380 | 194,454 | 74 |
| map / stable | 100,000 | insert_existing_single | 730,868 | 730,974 | 106 | 634,935 | 635,041 | 106 |
| map / stable | 100,000 | insert_new_single | 716,422 | 716,528 | 106 | 620,489 | 620,595 | 106 |
| map / retained | 100,000 | is_empty | 104,541 | 104,548 | 7 | 12,222 | 12,229 | 7 |
| map / stable | 100,000 | is_empty | 185,596 | 185,603 | 7 | 92,947 | 92,954 | 7 |
| map / retained | 100,000 | iter_from_seek75_page32 | 801,153 | 801,287 | 134 | 708,834 | 708,968 | 134 |
| map / stable | 100,000 | iter_from_seek75_page32 | 335,700 | 335,834 | 134 | 242,923 | 243,057 | 134 |
| map / retained | 100,000 | iter_prefix32 | 383,298 | 383,417 | 119 | 290,979 | 291,098 | 119 |
| map / stable | 100,000 | iter_prefix32 | 317,149 | 317,268 | 119 | 224,372 | 224,491 | 119 |
| map / retained | 100,000 | iter_rev_from_seek75_page32 | 717,539 | 717,639 | 100 | 625,220 | 625,320 | 100 |
| map / stable | 100,000 | iter_rev_from_seek75_page32 | 411,390 | 411,490 | 100 | 318,613 | 318,713 | 100 |
| map / retained | 100,000 | iter_rev_prefix32 | 652,978 | 653,078 | 100 | 560,659 | 560,759 | 100 |
| map / stable | 100,000 | iter_rev_prefix32 | 426,829 | 426,929 | 100 | 334,052 | 334,152 | 100 |
| map / retained | 100,000 | keys_prefix32 | 291,760 | 291,879 | 119 | 199,441 | 199,560 | 119 |
| map / stable | 100,000 | keys_prefix32 | 305,787 | 305,906 | 119 | 213,010 | 213,129 | 119 |
| map / retained | 100,000 | keys_range_rev_seek75_page32 | 632,959 | 633,085 | 126 | 540,644 | 540,770 | 126 |
| map / stable | 100,000 | keys_range_rev_seek75_page32 | 407,770 | 407,896 | 126 | 314,997 | 315,123 | 126 |
| map / retained | 100,000 | keys_range_seek75_page32 | 548,552 | 548,686 | 134 | 456,237 | 456,371 | 134 |
| map / stable | 100,000 | keys_range_seek75_page32 | 323,363 | 323,497 | 134 | 230,590 | 230,724 | 134 |
| map / retained | 100,000 | keys_rev_prefix32 | 559,565 | 559,665 | 100 | 467,246 | 467,346 | 100 |
| map / stable | 100,000 | keys_rev_prefix32 | 413,592 | 413,692 | 100 | 320,815 | 320,915 | 100 |
| map / retained | 100,000 | keys_try_next_seek75_page32 | 549,075 | 549,209 | 134 | 456,756 | 456,890 | 134 |
| map / stable | 100,000 | keys_try_next_seek75_page32 | 323,886 | 324,020 | 134 | 231,109 | 231,243 | 134 |
| map / retained | 100,000 | last | 468,718 | 548,792 | 80,074 | 376,399 | 456,473 | 80,074 |
| map / stable | 100,000 | last | 402,065 | 402,139 | 74 | 309,288 | 309,362 | 74 |
| map / retained | 100,000 | len | 104,539 | 104,546 | 7 | 12,220 | 12,227 | 7 |
| map / stable | 100,000 | len | 185,594 | 185,601 | 7 | 92,945 | 92,952 | 7 |
| map / retained | 100,000 | new | 258,895 | 258,986 | 91 | 161,530 | 161,621 | 91 |
| map / stable | 100,000 | new | 416,670 | 418,214 | 1,544 | 318,861 | 320,405 | 1,544 |
| map / retained | 100,000 | pop_first | 302,568 | 302,704 | 136 | 207,082 | 207,218 | 136 |
| map / stable | 100,000 | pop_first | 475,811 | 475,947 | 136 | 379,878 | 380,014 | 136 |
| map / retained | 100,000 | pop_last | 547,541 | 627,647 | 80,106 | 452,055 | 532,161 | 80,106 |
| map / stable | 100,000 | pop_last | 560,784 | 560,890 | 106 | 464,851 | 464,957 | 106 |
| map / stable | 100,000 | put_existing_single | 730,173 | 730,279 | 106 | 634,240 | 634,346 | 106 |
| map / stable | 100,000 | put_new_single | 715,727 | 715,833 | 106 | 619,794 | 619,900 | 106 |
| map / retained | 100,000 | range_rev_seek75_page32 | 891,137 | 891,263 | 126 | 798,822 | 798,948 | 126 |
| map / stable | 100,000 | range_rev_seek75_page32 | 670,920 | 671,046 | 126 | 578,147 | 578,273 | 126 |
| map / retained | 100,000 | range_seek75_page32 | 806,405 | 806,539 | 134 | 714,086 | 714,220 | 134 |
| map / stable | 100,000 | range_seek75_page32 | 586,188 | 586,322 | 134 | 493,411 | 493,545 | 134 |
| map / retained | 100,000 | read_keys_rev_seek75_page32 | 633,037 | 633,163 | 126 | 540,722 | 540,848 | 126 |
| map / stable | 100,000 | read_keys_rev_seek75_page32 | 407,848 | 407,974 | 126 | 315,075 | 315,201 | 126 |
| map / retained | 100,000 | read_keys_seek75_page32 | 548,396 | 548,530 | 134 | 456,081 | 456,215 | 134 |
| map / stable | 100,000 | read_keys_seek75_page32 | 323,207 | 323,341 | 134 | 230,434 | 230,568 | 134 |
| map / retained | 100,000 | read_page_rev_seek75_page32 | 889,666 | 889,792 | 126 | 797,351 | 797,477 | 126 |
| map / stable | 100,000 | read_page_rev_seek75_page32 | 669,449 | 669,575 | 126 | 576,676 | 576,802 | 126 |
| map / retained | 100,000 | read_page_seek75_page32 | 804,759 | 804,893 | 134 | 712,444 | 712,578 | 134 |
| map / stable | 100,000 | read_page_seek75_page32 | 584,542 | 584,676 | 134 | 491,769 | 491,903 | 134 |
| map / retained | 100,000 | remove_hit_single | 556,279 | 556,385 | 106 | 460,793 | 460,899 | 106 |
| map / stable | 100,000 | remove_hit_single | 569,418 | 569,524 | 106 | 473,485 | 473,591 | 106 |
| map / retained | 100,000 | remove_miss_single | 367,218 | 367,296 | 78 | 271,732 | 271,810 | 78 |
| map / stable | 100,000 | remove_miss_single | 300,450 | 300,528 | 78 | 204,517 | 204,595 | 78 |
| map / stable | 100,000 | replace_hit_single | 732,516 | 732,622 | 106 | 636,583 | 636,689 | 106 |
| map / retained | 100,000 | replace_miss_single | 366,909 | 366,987 | 78 | 271,423 | 271,501 | 78 |
| map / stable | 100,000 | replace_miss_single | 300,141 | 300,219 | 78 | 204,208 | 204,286 | 78 |
| map / retained | 100,000 | reverse_cursor_keys_seek75_page32 | 544,358 | 544,458 | 100 | 452,039 | 452,139 | 100 |
| map / stable | 100,000 | reverse_cursor_keys_seek75_page32 | 398,385 | 398,485 | 100 | 305,608 | 305,708 | 100 |
| map / retained | 100,000 | reverse_cursor_values_seek75_page32 | 717,311 | 717,411 | 100 | 624,992 | 625,092 | 100 |
| map / stable | 100,000 | reverse_cursor_values_seek75_page32 | 411,162 | 411,262 | 100 | 318,385 | 318,485 | 100 |
| map / retained | 100,000 | reverse_keys_try_next_seek75_page32 | 543,872 | 543,972 | 100 | 451,553 | 451,653 | 100 |
| map / stable | 100,000 | reverse_keys_try_next_seek75_page32 | 397,899 | 397,999 | 100 | 305,122 | 305,222 | 100 |
| map / retained | 100,000 | reverse_try_next_key_seek75_page32 | 543,862 | 543,962 | 100 | 451,543 | 451,643 | 100 |
| map / stable | 100,000 | reverse_try_next_key_seek75_page32 | 397,889 | 397,989 | 100 | 305,112 | 305,212 | 100 |
| map / retained | 100,000 | reverse_try_next_seek75_page32 | 716,419 | 716,519 | 100 | 624,100 | 624,200 | 100 |
| map / stable | 100,000 | reverse_try_next_seek75_page32 | 410,270 | 410,370 | 100 | 317,493 | 317,593 | 100 |
| map / retained | 100,000 | reverse_values_try_next_seek75_page32 | 716,282 | 716,382 | 100 | 623,963 | 624,063 | 100 |
| map / stable | 100,000 | reverse_values_try_next_seek75_page32 | 410,133 | 410,233 | 100 | 317,356 | 317,456 | 100 |
| map / retained | 100,000 | storage | 103,045 | 103,052 | 7 | 10,726 | 10,733 | 7 |
| map / stable | 100,000 | storage | 184,100 | 184,107 | 7 | 91,451 | 91,458 | 7 |
| map / stable | 100,000 | swap_existing_single | 731,394 | 731,500 | 106 | 635,461 | 635,567 | 106 |
| map / stable | 100,000 | swap_new_single | 716,445 | 716,551 | 106 | 620,512 | 620,618 | 106 |
| map / stable | 100,000 | take_entry_hit_single | 570,010 | 570,116 | 106 | 474,077 | 474,183 | 106 |
| map / retained | 100,000 | take_entry_miss_single | 367,713 | 367,791 | 78 | 272,227 | 272,305 | 78 |
| map / stable | 100,000 | take_entry_miss_single | 300,945 | 301,023 | 78 | 205,012 | 205,090 | 78 |
| map / stable | 100,000 | take_hit_single | 569,931 | 570,037 | 106 | 473,998 | 474,104 | 106 |
| map / retained | 100,000 | take_miss_single | 367,226 | 367,304 | 78 | 271,740 | 271,818 | 78 |
| map / stable | 100,000 | take_miss_single | 300,458 | 300,536 | 78 | 204,525 | 204,603 | 78 |
| map / stable | 100,000 | try_extend_new32 | 3,576,133 | 3,657,247 | 81,114 | 3,480,200 | 3,561,314 | 81,114 |
| map / retained | 100,000 | try_fold_prefix32 | 414,942 | 415,061 | 119 | 322,623 | 322,742 | 119 |
| map / stable | 100,000 | try_fold_prefix32 | 348,793 | 348,912 | 119 | 256,016 | 256,135 | 119 |
| map / retained | 100,000 | try_next_key_seek75_page32 | 547,221 | 547,355 | 134 | 454,902 | 455,036 | 134 |
| map / stable | 100,000 | try_next_key_seek75_page32 | 322,032 | 322,166 | 134 | 229,255 | 229,389 | 134 |
| map / retained | 100,000 | try_next_seek75_page32 | 800,607 | 800,741 | 134 | 708,288 | 708,422 | 134 |
| map / stable | 100,000 | try_next_seek75_page32 | 335,154 | 335,288 | 134 | 242,377 | 242,511 | 134 |
| map / stable | 100,000 | upsert_existing_single | 732,567 | 732,673 | 106 | 636,634 | 636,740 | 106 |
| map / stable | 100,000 | upsert_new_single | 826,677 | 826,854 | 177 | 730,744 | 730,921 | 177 |
| map / retained | 100,000 | values_prefix32 | 382,704 | 382,823 | 119 | 290,385 | 290,504 | 119 |
| map / stable | 100,000 | values_prefix32 | 316,555 | 316,674 | 119 | 223,778 | 223,897 | 119 |
| map / retained | 100,000 | values_try_next_seek75_page32 | 800,440 | 800,574 | 134 | 708,121 | 708,255 | 134 |
| map / stable | 100,000 | values_try_next_seek75_page32 | 334,987 | 335,121 | 134 | 242,210 | 242,344 | 134 |
| node-store / retained | 100 | contains-batch | 331,414 | 332,343 | 929 | 239,095 | 240,024 | 929 |
| node-store / stable | 100 | contains-batch | 642,167 | 643,096 | 929 | 549,390 | 550,319 | 929 |
| node-store / retained | 100 | contains-missing | 116,159 | 116,192 | 33 | 23,840 | 23,873 | 33 |
| node-store / stable | 100 | contains-missing | 206,102 | 206,135 | 33 | 113,329 | 113,362 | 33 |
| node-store / retained | 100 | contains-single | 110,701 | 110,734 | 33 | 18,382 | 18,415 | 33 |
| node-store / stable | 100 | contains-single | 200,728 | 200,761 | 33 | 107,951 | 107,984 | 33 |
| node-store / retained | 100 | edit-batch | 1,435,944 | 1,438,909 | 2,965 | 1,340,396 | 1,343,361 | 2,965 |
| node-store / stable | 100 | edit-batch | 2,076,019 | 2,078,984 | 2,965 | 1,980,013 | 1,982,978 | 2,965 |
| node-store / retained | 100 | edit-single | 223,223 | 223,314 | 91 | 127,675 | 127,766 | 91 |
| node-store / stable | 100 | edit-single | 400,535 | 400,626 | 91 | 304,529 | 304,620 | 91 |
| node-store / retained | 100 | get-batch | 346,699 | 347,628 | 929 | 254,380 | 255,309 | 929 |
| node-store / stable | 100 | get-batch | 681,860 | 682,789 | 929 | 589,083 | 590,012 | 929 |
| node-store / retained | 100 | get-missing | 116,264 | 116,297 | 33 | 23,945 | 23,978 | 33 |
| node-store / stable | 100 | get-missing | 206,207 | 206,240 | 33 | 113,434 | 113,467 | 33 |
| node-store / retained | 100 | get-single | 111,190 | 111,223 | 33 | 18,871 | 18,904 | 33 |
| node-store / stable | 100 | get-single | 201,002 | 201,035 | 33 | 108,225 | 108,258 | 33 |
| node-store / retained | 100 | ids-full | 250,033 | 250,231 | 198 | 157,714 | 157,912 | 198 |
| node-store / stable | 100 | ids-full | 344,361 | 344,559 | 198 | 251,584 | 251,782 | 198 |
| node-store / retained | 100 | ids-try-next | 248,627 | 248,825 | 198 | 156,308 | 156,506 | 198 |
| node-store / stable | 100 | ids-try-next | 342,977 | 343,175 | 198 | 250,200 | 250,398 | 198 |
| node-store / retained | 100 | insert-single | 233,503 | 233,566 | 63 | 137,716 | 137,779 | 63 |
| node-store / stable | 100 | insert-single | 402,729 | 402,792 | 63 | 306,356 | 306,419 | 63 |
| node-store / retained | 100 | is-empty | 104,453 | 104,460 | 7 | 12,134 | 12,141 | 7 |
| node-store / stable | 100 | is-empty | 185,908 | 185,915 | 7 | 93,145 | 93,152 | 7 |
| node-store / retained | 100 | iter-from-after-last | 122,270 | 122,303 | 33 | 29,951 | 29,984 | 33 |
| node-store / stable | 100 | iter-from-after-last | 212,081 | 212,114 | 33 | 119,304 | 119,337 | 33 |
| node-store / retained | 100 | iter-from-middle | 154,339 | 154,432 | 93 | 62,020 | 62,113 | 93 |
| node-store / stable | 100 | iter-from-middle | 245,218 | 245,311 | 93 | 152,441 | 152,534 | 93 |
| node-store / retained | 100 | iter-full | 197,796 | 197,994 | 198 | 105,477 | 105,675 | 198 |
| node-store / stable | 100 | iter-full | 292,433 | 292,631 | 198 | 199,656 | 199,854 | 198 |
| node-store / retained | 100 | iter-ids-full | 250,094 | 250,292 | 198 | 157,775 | 157,973 | 198 |
| node-store / stable | 100 | iter-ids-full | 344,422 | 344,620 | 198 | 251,645 | 251,843 | 198 |
| node-store / retained | 100 | iter-try-next | 196,434 | 196,632 | 198 | 104,115 | 104,313 | 198 |
| node-store / stable | 100 | iter-try-next | 291,087 | 291,285 | 198 | 198,310 | 198,508 | 198 |
| node-store / retained | 100 | iter-try-next-id | 248,601 | 248,799 | 198 | 156,282 | 156,480 | 198 |
| node-store / stable | 100 | iter-try-next-id | 342,951 | 343,149 | 198 | 250,174 | 250,372 | 198 |
| node-store / retained | 100 | len | 104,462 | 104,469 | 7 | 12,143 | 12,150 | 7 |
| node-store / stable | 100 | len | 185,917 | 185,924 | 7 | 93,154 | 93,161 | 7 |
| node-store / retained | 100 | remove-missing | 137,332 | 137,367 | 35 | 41,763 | 41,798 | 35 |
| node-store / stable | 100 | remove-missing | 227,025 | 227,060 | 35 | 131,009 | 131,044 | 35 |
| node-store / retained | 100 | scan-after-last | 121,322 | 121,355 | 33 | 29,003 | 29,036 | 33 |
| node-store / stable | 100 | scan-after-last | 210,916 | 210,949 | 33 | 118,139 | 118,172 | 33 |
| node-store / retained | 100 | scan-after-removed | 270,421 | 270,514 | 93 | 177,837 | 177,930 | 93 |
| node-store / stable | 100 | scan-after-removed | 350,438 | 350,531 | 93 | 257,535 | 257,628 | 93 |
| node-store / retained | 100 | scan-middle | 243,061 | 243,154 | 93 | 150,731 | 150,824 | 93 |
| node-store / stable | 100 | scan-middle | 360,468 | 360,561 | 93 | 267,426 | 267,519 | 93 |
| node-store / retained | 100 | scan-pages-256 | 229,065 | 229,263 | 198 | 136,746 | 136,944 | 198 |
| node-store / stable | 100 | scan-pages-256 | 338,150 | 338,348 | 198 | 245,373 | 245,571 | 198 |
| node-store / retained | 100 | scan-pages-32 | 270,091 | 270,367 | 276 | 177,772 | 178,048 | 276 |
| node-store / stable | 100 | scan-pages-32 | 400,616 | 400,892 | 276 | 307,839 | 308,115 | 276 |
| node-store / retained | 100 | scan-prefix | 234,509 | 234,587 | 78 | 142,179 | 142,257 | 78 |
| node-store / stable | 100 | scan-prefix | 340,919 | 340,997 | 78 | 247,877 | 247,955 | 78 |
| node-store / retained | 10,000 | contains-missing | 359,505 | 359,579 | 74 | 267,186 | 267,260 | 74 |
| node-store / stable | 10,000 | contains-missing | 293,509 | 293,583 | 74 | 200,730 | 200,804 | 74 |
| node-store / retained | 10,000 | contains-single | 274,673 | 354,747 | 80,074 | 182,094 | 262,168 | 80,074 |
| node-store / stable | 10,000 | contains-single | 288,087 | 288,161 | 74 | 195,064 | 195,138 | 74 |
| node-store / retained | 10,000 | edit-single | 629,338 | 709,515 | 80,177 | 533,546 | 613,723 | 80,177 |
| node-store / stable | 10,000 | edit-single | 733,761 | 733,938 | 177 | 637,610 | 637,787 | 177 |
| node-store / retained | 10,000 | get-missing | 359,601 | 359,675 | 74 | 267,282 | 267,356 | 74 |
| node-store / stable | 10,000 | get-missing | 293,614 | 293,688 | 74 | 200,835 | 200,909 | 74 |
| node-store / retained | 10,000 | get-single | 355,162 | 435,236 | 80,074 | 262,583 | 342,657 | 80,074 |
| node-store / stable | 10,000 | get-single | 288,689 | 288,763 | 74 | 195,666 | 195,740 | 74 |
| node-store / retained | 10,000 | is-empty | 105,197 | 105,204 | 7 | 12,618 | 12,625 | 7 |
| node-store / stable | 10,000 | is-empty | 186,312 | 186,319 | 7 | 93,394 | 93,401 | 7 |
| node-store / retained | 10,000 | iter-from-after-last | 369,911 | 369,985 | 74 | 277,332 | 277,406 | 74 |
| node-store / stable | 10,000 | iter-from-after-last | 303,334 | 303,408 | 74 | 210,311 | 210,385 | 74 |
| node-store / retained | 10,000 | iter-from-middle | 391,643 | 471,777 | 80,134 | 299,064 | 379,198 | 80,134 |
| node-store / stable | 10,000 | iter-from-middle | 486,590 | 486,724 | 134 | 393,567 | 393,701 | 134 |
| node-store / retained | 10,000 | len | 105,206 | 105,213 | 7 | 12,627 | 12,634 | 7 |
| node-store / stable | 10,000 | len | 186,321 | 186,328 | 7 | 93,403 | 93,410 | 7 |
| node-store / retained | 10,000 | remove-missing | 379,170 | 379,248 | 78 | 283,611 | 283,689 | 78 |
| node-store / stable | 10,000 | remove-missing | 313,916 | 313,994 | 78 | 217,650 | 217,728 | 78 |
| node-store / retained | 10,000 | scan-after-last | 368,965 | 369,039 | 74 | 276,386 | 276,460 | 74 |
| node-store / stable | 10,000 | scan-after-last | 302,497 | 302,571 | 74 | 209,474 | 209,548 | 74 |
| node-store / stable | 10,000 | scan-after-removed | 601,489 | 601,623 | 134 | 508,948 | 509,082 | 134 |
| node-store / retained | 10,000 | scan-middle | 490,676 | 570,810 | 80,134 | 398,097 | 478,231 | 80,134 |
| node-store / stable | 10,000 | scan-middle | 604,052 | 604,186 | 134 | 511,263 | 511,397 | 134 |
| node-store / retained | 10,000 | scan-prefix | 323,579 | 323,698 | 119 | 231,000 | 231,119 | 119 |
| node-store / stable | 10,000 | scan-prefix | 429,334 | 429,453 | 119 | 336,545 | 336,664 | 119 |
| node-store / stable | 100,000 | contains-batch | 868,015 | 870,181 | 2,166 | 774,992 | 777,158 | 2,166 |
| node-store / retained | 100,000 | contains-missing | 277,125 | 357,199 | 80,074 | 184,800 | 264,874 | 80,074 |
| node-store / stable | 100,000 | contains-missing | 291,352 | 291,426 | 74 | 198,335 | 198,409 | 74 |
| node-store / retained | 100,000 | contains-single | 351,953 | 352,027 | 74 | 259,394 | 259,468 | 74 |
| node-store / stable | 100,000 | contains-single | 285,852 | 285,926 | 74 | 192,816 | 192,890 | 74 |
| node-store / retained | 100,000 | edit-single | 706,924 | 707,101 | 177 | 611,132 | 611,309 | 177 |
| node-store / stable | 100,000 | edit-single | 811,855 | 812,032 | 177 | 715,603 | 715,780 | 177 |
| node-store / stable | 100,000 | get-batch | 907,708 | 909,874 | 2,166 | 814,685 | 816,851 | 2,166 |
| node-store / retained | 100,000 | get-missing | 277,239 | 357,313 | 80,074 | 184,914 | 264,988 | 80,074 |
| node-store / stable | 100,000 | get-missing | 291,457 | 291,531 | 74 | 198,440 | 198,514 | 74 |
| node-store / retained | 100,000 | get-single | 432,562 | 432,636 | 74 | 340,003 | 340,077 | 74 |
| node-store / stable | 100,000 | get-single | 286,459 | 286,533 | 74 | 193,423 | 193,497 | 74 |
| node-store / stable | 100,000 | insert-batch | 3,213,657 | 3,367,227 | 153,570 | 3,117,263 | 3,270,833 | 153,570 |
| node-store / stable | 100,000 | insert-single | 1,127,991 | 1,286,036 | 158,045 | 1,031,359 | 1,189,404 | 158,045 |
| node-store / retained | 100,000 | is-empty | 105,168 | 105,175 | 7 | 12,609 | 12,616 | 7 |
| node-store / stable | 100,000 | is-empty | 186,423 | 186,430 | 7 | 93,505 | 93,512 | 7 |
| node-store / retained | 100,000 | iter-from-after-last | 289,928 | 370,002 | 80,074 | 197,369 | 277,443 | 80,074 |
| node-store / stable | 100,000 | iter-from-after-last | 303,827 | 303,901 | 74 | 210,791 | 210,865 | 74 |
| node-store / retained | 100,000 | iter-from-middle | 471,053 | 471,187 | 134 | 378,494 | 378,628 | 134 |
| node-store / stable | 100,000 | iter-from-middle | 486,256 | 486,390 | 134 | 393,220 | 393,354 | 134 |
| node-store / retained | 100,000 | len | 105,177 | 105,184 | 7 | 12,618 | 12,625 | 7 |
| node-store / stable | 100,000 | len | 186,432 | 186,439 | 7 | 93,514 | 93,521 | 7 |
| node-store / retained | 100,000 | remove-missing | 299,780 | 379,858 | 80,078 | 204,001 | 284,079 | 80,078 |
| node-store / stable | 100,000 | remove-missing | 314,017 | 314,095 | 78 | 217,771 | 217,849 | 78 |
| node-store / retained | 100,000 | scan-after-last | 289,080 | 369,154 | 80,074 | 196,521 | 276,595 | 80,074 |
| node-store / stable | 100,000 | scan-after-last | 302,864 | 302,938 | 74 | 209,828 | 209,902 | 74 |
| node-store / retained | 100,000 | scan-after-removed | 509,833 | 589,967 | 80,134 | 417,632 | 497,766 | 80,134 |
| node-store / stable | 100,000 | scan-after-removed | 609,284 | 609,418 | 134 | 516,495 | 516,629 | 134 |
| node-store / retained | 100,000 | scan-middle | 567,148 | 567,282 | 134 | 474,817 | 474,951 | 134 |
| node-store / stable | 100,000 | scan-middle | 592,829 | 592,963 | 134 | 499,916 | 500,050 | 134 |
| node-store / retained | 100,000 | scan-prefix | 334,658 | 334,777 | 119 | 242,202 | 242,321 | 119 |
| node-store / stable | 100,000 | scan-prefix | 433,155 | 433,274 | 119 | 340,108 | 340,227 | 119 |
| set / retained | 100 | all-false-first | 119,600 | 119,639 | 39 | 27,281 | 27,320 | 39 |
| set / stable | 100 | all-false-first | 209,355 | 209,394 | 39 | 116,578 | 116,617 | 39 |
| set / retained | 100 | all-true-full | 172,005 | 172,258 | 253 | 79,686 | 79,939 | 253 |
| set / stable | 100 | all-true-full | 264,896 | 265,149 | 253 | 172,119 | 172,372 | 253 |
| set / retained | 100 | any-first | 119,582 | 119,621 | 39 | 27,263 | 27,302 | 39 |
| set / stable | 100 | any-first | 209,337 | 209,376 | 39 | 116,560 | 116,599 | 39 |
| set / retained | 100 | any-miss | 171,985 | 172,238 | 253 | 79,666 | 79,919 | 253 |
| set / stable | 100 | any-miss | 264,876 | 265,129 | 253 | 172,099 | 172,352 | 253 |
| set / retained | 100 | contains-hit-32 | 309,403 | 310,532 | 1,129 | 217,084 | 218,213 | 1,129 |
| set / stable | 100 | contains-hit-32 | 620,044 | 621,173 | 1,129 | 527,267 | 528,396 | 1,129 |
| set / retained | 100 | contains-miss-32 | 397,639 | 398,468 | 829 | 305,320 | 306,149 | 829 |
| set / stable | 100 | contains-miss-32 | 708,280 | 709,109 | 829 | 615,503 | 616,332 | 829 |
| set / retained | 100 | difference-half-overlap | 2,702,110 | 2,712,075 | 9,965 | 2,604,638 | 2,614,596 | 9,958 |
| set / retained | 100 | difference-into-half-overlap-bounded | 3,060,404 | 3,066,269 | 5,865 | 2,964,918 | 2,970,783 | 5,865 |
| set / retained | 100 | extend-existing-32 | 1,395,388 | 1,398,001 | 2,613 | 1,300,047 | 1,302,660 | 2,613 |
| set / stable | 100 | extend-existing-32 | 1,783,042 | 1,785,655 | 2,613 | 1,687,243 | 1,689,856 | 2,613 |
| set / retained | 100 | find-first | 119,548 | 119,587 | 39 | 27,229 | 27,268 | 39 |
| set / stable | 100 | find-first | 209,303 | 209,342 | 39 | 116,526 | 116,565 | 39 |
| set / retained | 100 | find-last | 171,666 | 171,916 | 250 | 79,347 | 79,597 | 250 |
| set / stable | 100 | find-last | 264,557 | 264,807 | 250 | 171,780 | 172,030 | 250 |
| set / retained | 100 | find-miss | 171,754 | 172,007 | 253 | 79,435 | 79,688 | 253 |
| set / stable | 100 | find-miss | 264,645 | 264,898 | 253 | 171,868 | 172,121 | 253 |
| set / retained | 100 | first | 119,949 | 119,988 | 39 | 27,630 | 27,669 | 39 |
| set / stable | 100 | first | 209,704 | 209,743 | 39 | 116,927 | 116,966 | 39 |
| set / retained | 100 | fold-full | 170,989 | 171,242 | 253 | 78,670 | 78,923 | 253 |
| set / stable | 100 | fold-full | 263,880 | 264,133 | 253 | 171,103 | 171,356 | 253 |
| set / retained | 100 | for-each-full | 171,680 | 171,933 | 253 | 79,361 | 79,614 | 253 |
| set / stable | 100 | for-each-full | 264,571 | 264,824 | 253 | 171,794 | 172,047 | 253 |
| set / retained | 100 | get-hit-32 | 308,770 | 309,963 | 1,193 | 216,451 | 217,644 | 1,193 |
| set / stable | 100 | get-hit-32 | 619,411 | 620,604 | 1,193 | 526,634 | 527,827 | 1,193 |
| set / retained | 100 | get-miss-32 | 396,590 | 397,483 | 893 | 304,271 | 305,164 | 893 |
| set / stable | 100 | get-miss-32 | 707,231 | 708,124 | 893 | 614,454 | 615,347 | 893 |
| set / retained | 100 | insert-existing-32 | 1,377,430 | 1,380,043 | 2,613 | 1,281,975 | 1,284,588 | 2,613 |
| set / stable | 100 | insert-existing-32 | 1,765,084 | 1,767,697 | 2,613 | 1,669,171 | 1,671,784 | 2,613 |
| set / retained | 100 | insert-new-one | 224,312 | 224,372 | 60 | 128,826 | 128,886 | 60 |
| set / stable | 100 | insert-new-one | 393,963 | 394,023 | 60 | 298,030 | 298,090 | 60 |
| set / retained | 100 | intersection-half-overlap | 2,713,424 | 2,723,389 | 9,965 | 2,615,952 | 2,625,910 | 9,958 |
| set / retained | 100 | intersection-into-half-overlap-bounded | 3,009,444 | 3,015,309 | 5,865 | 2,913,958 | 2,919,823 | 5,865 |
| set / retained | 100 | is-empty | 104,401 | 104,408 | 7 | 12,082 | 12,089 | 7 |
| set / stable | 100 | is-empty | 185,456 | 185,463 | 7 | 92,807 | 92,814 | 7 |
| set / retained | 100 | iter-from-75pct-32 | 130,362 | 130,441 | 79 | 38,043 | 38,122 | 79 |
| set / stable | 100 | iter-from-75pct-32 | 220,901 | 220,980 | 79 | 128,124 | 128,203 | 79 |
| set / retained | 100 | iter-full | 172,866 | 173,116 | 250 | 80,547 | 80,797 | 250 |
| set / stable | 100 | iter-full | 265,757 | 266,007 | 250 | 172,980 | 173,230 | 250 |
| set / retained | 100 | iter-prefix-32 | 133,490 | 133,588 | 98 | 41,171 | 41,269 | 98 |
| set / stable | 100 | iter-prefix-32 | 224,029 | 224,127 | 98 | 131,252 | 131,350 | 98 |
| set / retained | 100 | iter-reverse-from-75pct-32 | 140,916 | 140,965 | 49 | 48,597 | 48,646 | 49 |
| set / stable | 100 | iter-reverse-from-75pct-32 | 231,455 | 231,504 | 49 | 138,678 | 138,727 | 49 |
| set / retained | 100 | iter-reverse-full | 180,113 | 180,255 | 142 | 87,794 | 87,936 | 142 |
| set / stable | 100 | iter-reverse-full | 273,004 | 273,146 | 142 | 180,227 | 180,369 | 142 |
| set / retained | 100 | iter-reverse-prefix-32 | 136,514 | 136,563 | 49 | 44,195 | 44,244 | 49 |
| set / stable | 100 | iter-reverse-prefix-32 | 227,053 | 227,102 | 49 | 134,276 | 134,325 | 49 |
| set / retained | 100 | last | 124,157 | 124,180 | 23 | 31,838 | 31,861 | 23 |
| set / stable | 100 | last | 213,912 | 213,935 | 23 | 121,135 | 121,158 | 23 |
| set / retained | 100 | len | 104,410 | 104,417 | 7 | 12,091 | 12,098 | 7 |
| set / stable | 100 | len | 185,465 | 185,472 | 7 | 92,816 | 92,823 | 7 |
| set / stable | 100 | new-empty | 425,782 | 425,866 | 84 | 328,081 | 328,165 | 84 |
| set / retained | 100 | range-empty | 119,597 | 119,623 | 26 | 27,278 | 27,304 | 26 |
| set / stable | 100 | range-empty | 209,352 | 209,378 | 26 | 116,575 | 116,601 | 26 |
| set / retained | 100 | range-middle-32 | 145,376 | 145,487 | 111 | 53,057 | 53,168 | 111 |
| set / stable | 100 | range-middle-32 | 236,699 | 236,810 | 111 | 143,922 | 144,033 | 111 |
| set / retained | 100 | range-reverse-middle-32 | 151,467 | 151,542 | 75 | 59,148 | 59,223 | 75 |
| set / stable | 100 | range-reverse-middle-32 | 242,790 | 242,865 | 75 | 150,013 | 150,088 | 75 |
| set / retained | 100 | read-page-middle-32 | 144,951 | 145,062 | 111 | 52,632 | 52,743 | 111 |
| set / stable | 100 | read-page-middle-32 | 236,274 | 236,385 | 111 | 143,497 | 143,608 | 111 |
| set / retained | 100 | read-page-reverse-middle-32 | 151,701 | 151,776 | 75 | 59,382 | 59,457 | 75 |
| set / stable | 100 | read-page-reverse-middle-32 | 243,024 | 243,099 | 75 | 150,247 | 150,322 | 75 |
| set / retained | 100 | remove-miss-32 | 716,545 | 717,438 | 893 | 621,090 | 621,983 | 893 |
| set / stable | 100 | remove-miss-32 | 1,027,175 | 1,028,068 | 893 | 931,262 | 932,155 | 893 |
| set / retained | 100 | take-miss-32 | 716,723 | 717,616 | 893 | 621,268 | 622,161 | 893 |
| set / stable | 100 | take-miss-32 | 1,027,353 | 1,028,246 | 893 | 931,440 | 932,333 | 893 |
| set / retained | 100 | try-extend-existing-32 | 1,395,224 | 1,397,837 | 2,613 | 1,299,883 | 1,302,496 | 2,613 |
| set / stable | 100 | try-extend-existing-32 | 1,782,878 | 1,785,491 | 2,613 | 1,687,079 | 1,689,692 | 2,613 |
| set / retained | 100 | try-fold-full | 248,942 | 249,195 | 253 | 156,623 | 156,876 | 253 |
| set / stable | 100 | try-fold-full | 341,833 | 342,086 | 253 | 249,056 | 249,309 | 253 |
| set / retained | 100 | try-next-prefix-32 | 132,687 | 132,785 | 98 | 40,368 | 40,466 | 98 |
| set / stable | 100 | try-next-prefix-32 | 223,226 | 223,324 | 98 | 130,449 | 130,547 | 98 |
| set / retained | 100 | try-next-reverse-prefix-32 | 135,122 | 135,171 | 49 | 42,803 | 42,852 | 49 |
| set / stable | 100 | try-next-reverse-prefix-32 | 225,661 | 225,710 | 49 | 132,884 | 132,933 | 49 |
| set / retained | 10,000 | all-false-first | 200,621 | 200,711 | 90 | 108,302 | 108,392 | 90 |
| set / stable | 10,000 | all-false-first | 293,864 | 293,954 | 90 | 201,087 | 201,177 | 90 |
| set / retained | 10,000 | any-first | 200,603 | 200,693 | 90 | 108,284 | 108,374 | 90 |
| set / stable | 10,000 | any-first | 293,846 | 293,936 | 90 | 201,069 | 201,159 | 90 |
| set / retained | 10,000 | contains-hit-32 | 508,192 | 510,658 | 2,466 | 415,991 | 418,457 | 2,466 |
| set / stable | 10,000 | contains-hit-32 | 930,438 | 932,904 | 2,466 | 837,779 | 840,245 | 2,466 |
| set / retained | 10,000 | contains-miss-32 | 785,586 | 787,737 | 2,151 | 693,385 | 695,536 | 2,151 |
| set / stable | 10,000 | contains-miss-32 | 1,207,832 | 1,209,983 | 2,151 | 1,115,173 | 1,117,324 | 2,151 |
| set / retained | 10,000 | extend-existing-32 | 1,711,969 | 1,715,998 | 4,029 | 1,616,483 | 1,620,512 | 4,029 |
| set / stable | 10,000 | extend-existing-32 | 2,211,228 | 2,215,257 | 4,029 | 2,115,295 | 2,119,324 | 4,029 |
| set / retained | 10,000 | extend-new-32 | 2,451,951 | 2,452,177 | 226 | 2,356,465 | 2,356,691 | 226 |
| set / stable | 10,000 | extend-new-32 | 2,953,082 | 2,957,226 | 4,144 | 2,857,149 | 2,861,293 | 4,144 |
| set / retained | 10,000 | find-first | 200,569 | 200,659 | 90 | 108,250 | 108,340 | 90 |
| set / stable | 10,000 | find-first | 293,812 | 293,902 | 90 | 201,035 | 201,125 | 90 |
| set / retained | 10,000 | first | 200,970 | 201,060 | 90 | 108,651 | 108,741 | 90 |
| set / stable | 10,000 | first | 294,213 | 294,303 | 90 | 201,436 | 201,526 | 90 |
| set / retained | 10,000 | get-hit-32 | 507,815 | 510,409 | 2,594 | 415,614 | 418,208 | 2,594 |
| set / stable | 10,000 | get-hit-32 | 930,061 | 932,655 | 2,594 | 837,402 | 839,996 | 2,594 |
| set / retained | 10,000 | get-miss-32 | 784,793 | 787,072 | 2,279 | 692,592 | 694,871 | 2,279 |
| set / stable | 10,000 | get-miss-32 | 1,207,039 | 1,209,318 | 2,279 | 1,114,380 | 1,116,659 | 2,279 |
| set / retained | 10,000 | insert-existing-32 | 1,715,548 | 1,719,577 | 4,029 | 1,620,207 | 1,624,236 | 4,029 |
| set / stable | 10,000 | insert-existing-32 | 2,214,818 | 2,218,847 | 4,029 | 2,119,019 | 2,123,048 | 4,029 |
| set / retained | 10,000 | insert-new-32 | 2,443,190 | 2,443,416 | 226 | 2,347,849 | 2,348,075 | 226 |
| set / stable | 10,000 | insert-new-32 | 2,944,332 | 2,948,476 | 4,144 | 2,848,533 | 2,852,677 | 4,144 |
| set / retained | 10,000 | insert-new-one | 557,783 | 557,896 | 113 | 462,297 | 462,410 | 113 |
| set / stable | 10,000 | insert-new-one | 570,922 | 571,035 | 113 | 474,989 | 475,102 | 113 |
| set / retained | 10,000 | is-empty | 104,521 | 104,528 | 7 | 12,202 | 12,209 | 7 |
| set / stable | 10,000 | is-empty | 185,576 | 185,583 | 7 | 92,927 | 92,934 | 7 |
| set / retained | 10,000 | iter-from-75pct-32 | 465,927 | 466,089 | 162 | 373,608 | 373,770 | 162 |
| set / stable | 10,000 | iter-from-75pct-32 | 320,738 | 320,900 | 162 | 227,961 | 228,123 | 162 |
| set / retained | 10,000 | iter-prefix-32 | 294,810 | 294,959 | 149 | 202,491 | 202,640 | 149 |
| set / stable | 10,000 | iter-prefix-32 | 308,837 | 308,986 | 149 | 216,060 | 216,209 | 149 |
| set / retained | 10,000 | iter-reverse-from-75pct-32 | 522,869 | 522,995 | 126 | 430,550 | 430,676 | 126 |
| set / stable | 10,000 | iter-reverse-from-75pct-32 | 377,680 | 377,806 | 126 | 284,903 | 285,029 | 126 |
| set / retained | 10,000 | iter-reverse-prefix-32 | 512,843 | 512,943 | 100 | 420,524 | 420,624 | 100 |
| set / stable | 10,000 | iter-reverse-prefix-32 | 366,870 | 366,970 | 100 | 274,093 | 274,193 | 100 |
| set / retained | 10,000 | last | 417,254 | 417,328 | 74 | 324,935 | 325,009 | 74 |
| set / stable | 10,000 | last | 350,497 | 350,571 | 74 | 257,720 | 257,794 | 74 |
| set / retained | 10,000 | len | 104,530 | 104,537 | 7 | 12,211 | 12,218 | 7 |
| set / stable | 10,000 | len | 185,585 | 185,592 | 7 | 92,936 | 92,943 | 7 |
| set / stable | 10,000 | new-empty | 426,003 | 426,087 | 84 | 328,201 | 328,285 | 84 |
| set / retained | 10,000 | range-empty | 365,517 | 365,594 | 77 | 273,198 | 273,275 | 77 |
| set / stable | 10,000 | range-empty | 298,760 | 298,837 | 77 | 205,983 | 206,060 | 77 |
| set / stable | 10,000 | range-middle-32 | 320,453 | 320,615 | 162 | 227,676 | 227,838 | 162 |
| set / stable | 10,000 | range-reverse-middle-32 | 374,496 | 374,622 | 126 | 281,736 | 281,862 | 126 |
| set / stable | 10,000 | read-page-middle-32 | 319,608 | 319,770 | 162 | 226,863 | 227,025 | 162 |
| set / stable | 10,000 | read-page-reverse-middle-32 | 373,995 | 374,121 | 126 | 281,250 | 281,376 | 126 |
| set / retained | 10,000 | remove-miss-32 | 1,250,910 | 1,253,189 | 2,279 | 1,155,569 | 1,157,848 | 2,279 |
| set / stable | 10,000 | remove-miss-32 | 1,673,156 | 1,675,435 | 2,279 | 1,577,357 | 1,579,636 | 2,279 |
| set / retained | 10,000 | take-miss-32 | 1,251,120 | 1,253,399 | 2,279 | 1,155,779 | 1,158,058 | 2,279 |
| set / stable | 10,000 | take-miss-32 | 1,673,366 | 1,675,645 | 2,279 | 1,577,567 | 1,579,846 | 2,279 |
| set / retained | 10,000 | try-extend-existing-32 | 1,752,020 | 1,756,049 | 4,029 | 1,656,534 | 1,660,563 | 4,029 |
| set / stable | 10,000 | try-extend-existing-32 | 2,251,279 | 2,255,308 | 4,029 | 2,155,346 | 2,159,375 | 4,029 |
| set / retained | 10,000 | try-extend-new-32 | 2,468,254 | 2,468,480 | 226 | 2,372,768 | 2,372,994 | 226 |
| set / stable | 10,000 | try-extend-new-32 | 2,969,385 | 2,973,529 | 4,144 | 2,873,452 | 2,877,596 | 4,144 |
| set / retained | 10,000 | try-next-prefix-32 | 294,007 | 294,156 | 149 | 201,688 | 201,837 | 149 |
| set / stable | 10,000 | try-next-prefix-32 | 308,034 | 308,183 | 149 | 215,257 | 215,406 | 149 |
| set / retained | 10,000 | try-next-reverse-prefix-32 | 511,672 | 511,772 | 100 | 419,353 | 419,453 | 100 |
| set / stable | 10,000 | try-next-reverse-prefix-32 | 365,699 | 365,799 | 100 | 272,922 | 273,022 | 100 |
| set / retained | 100,000 | all-false-first | 203,818 | 203,908 | 90 | 111,499 | 111,589 | 90 |
| set / stable | 100,000 | all-false-first | 297,061 | 297,151 | 90 | 204,284 | 204,374 | 90 |
| set / retained | 100,000 | any-first | 203,800 | 203,890 | 90 | 111,481 | 111,571 | 90 |
| set / stable | 100,000 | any-first | 297,043 | 297,133 | 90 | 204,266 | 204,356 | 90 |
| set / retained | 100,000 | contains-hit-32 | 553,134 | 555,705 | 2,571 | 460,933 | 463,504 | 2,571 |
| set / retained | 100,000 | contains-miss-32 | 779,154 | 781,305 | 2,151 | 686,953 | 689,104 | 2,151 |
| set / stable | 100,000 | contains-miss-32 | 1,201,400 | 1,203,551 | 2,151 | 1,108,741 | 1,110,892 | 2,151 |
| set / stable | 100,000 | difference-into-half-overlap-bounded | 5,211,686,447 | 5,214,349,437 | 2,662,990 | 5,202,285,013 | 5,204,948,003 | 2,662,990 |
| set / retained | 100,000 | extend-new-32 | 2,698,702 | 2,699,160 | 458 | 2,603,216 | 2,603,674 | 458 |
| set / stable | 100,000 | extend-new-32 | 3,199,833 | 3,367,197 | 167,364 | 3,103,900 | 3,271,264 | 167,364 |
| set / retained | 100,000 | find-first | 203,766 | 203,856 | 90 | 111,447 | 111,537 | 90 |
| set / stable | 100,000 | find-first | 297,009 | 297,099 | 90 | 204,232 | 204,322 | 90 |
| set / retained | 100,000 | first | 204,167 | 204,257 | 90 | 111,848 | 111,938 | 90 |
| set / stable | 100,000 | first | 297,410 | 297,500 | 90 | 204,633 | 204,723 | 90 |
| set / retained | 100,000 | get-hit-32 | 552,757 | 555,456 | 2,699 | 460,556 | 463,255 | 2,699 |
| set / retained | 100,000 | get-miss-32 | 778,361 | 780,640 | 2,279 | 686,160 | 688,439 | 2,279 |
| set / stable | 100,000 | get-miss-32 | 1,200,607 | 1,202,886 | 2,279 | 1,107,948 | 1,110,227 | 2,279 |
| set / retained | 100,000 | insert-new-32 | 2,696,478 | 2,696,936 | 458 | 2,601,137 | 2,601,595 | 458 |
| set / stable | 100,000 | insert-new-32 | 3,197,620 | 3,364,984 | 167,364 | 3,101,821 | 3,269,185 | 167,364 |
| set / retained | 100,000 | insert-new-one | 556,733 | 556,846 | 113 | 461,247 | 461,360 | 113 |
| set / stable | 100,000 | insert-new-one | 569,872 | 569,985 | 113 | 473,939 | 474,052 | 113 |
| set / stable | 100,000 | intersection-into-half-overlap-bounded | 5,252,279,256 | 5,258,698,520 | 6,419,264 | 5,242,877,822 | 5,249,297,086 | 6,419,264 |
| set / retained | 100,000 | is-empty | 104,521 | 104,528 | 7 | 12,202 | 12,209 | 7 |
| set / stable | 100,000 | is-empty | 185,576 | 185,583 | 7 | 92,927 | 92,934 | 7 |
| set / retained | 100,000 | iter-from-75pct-32 | 542,408 | 542,570 | 162 | 450,089 | 450,251 | 162 |
| set / stable | 100,000 | iter-from-75pct-32 | 317,219 | 317,381 | 162 | 224,442 | 224,604 | 162 |
| set / stable | 100,000 | iter-prefix-32 | 312,453 | 312,602 | 149 | 219,676 | 219,825 | 149 |
| set / retained | 100,000 | iter-reverse-from-75pct-32 | 563,334 | 563,434 | 100 | 471,015 | 471,115 | 100 |
| set / stable | 100,000 | iter-reverse-from-75pct-32 | 417,361 | 417,461 | 100 | 324,584 | 324,684 | 100 |
| set / retained | 100,000 | iter-reverse-prefix-32 | 566,942 | 567,042 | 100 | 474,623 | 474,723 | 100 |
| set / stable | 100,000 | iter-reverse-prefix-32 | 420,969 | 421,069 | 100 | 328,192 | 328,292 | 100 |
| set / retained | 100,000 | last | 467,986 | 468,060 | 74 | 375,667 | 375,741 | 74 |
| set / stable | 100,000 | last | 401,229 | 401,303 | 74 | 308,452 | 308,526 | 74 |
| set / retained | 100,000 | len | 104,530 | 104,537 | 7 | 12,211 | 12,218 | 7 |
| set / stable | 100,000 | len | 185,585 | 185,592 | 7 | 92,936 | 92,943 | 7 |
| set / stable | 100,000 | new-empty | 426,003 | 426,087 | 84 | 328,201 | 328,285 | 84 |
| set / retained | 100,000 | range-empty | 365,185 | 365,262 | 77 | 272,866 | 272,943 | 77 |
| set / stable | 100,000 | range-empty | 298,428 | 298,505 | 77 | 205,651 | 205,728 | 77 |
| set / retained | 100,000 | range-middle-32 | 549,403 | 549,565 | 162 | 457,084 | 457,246 | 162 |
| set / stable | 100,000 | range-middle-32 | 324,214 | 324,376 | 162 | 231,437 | 231,599 | 162 |
| set / retained | 100,000 | range-reverse-middle-32 | 653,890 | 654,016 | 126 | 561,588 | 561,714 | 126 |
| set / stable | 100,000 | range-reverse-middle-32 | 428,701 | 428,827 | 126 | 335,941 | 336,067 | 126 |
| set / retained | 100,000 | read-page-middle-32 | 548,624 | 548,786 | 162 | 456,322 | 456,484 | 162 |
| set / stable | 100,000 | read-page-middle-32 | 323,435 | 323,597 | 162 | 230,675 | 230,837 | 162 |
| set / retained | 100,000 | read-page-reverse-middle-32 | 653,389 | 653,515 | 126 | 561,102 | 561,228 | 126 |
| set / stable | 100,000 | read-page-reverse-middle-32 | 428,200 | 428,326 | 126 | 335,455 | 335,581 | 126 |
| set / retained | 100,000 | remove-miss-32 | 1,230,206 | 1,232,485 | 2,279 | 1,134,865 | 1,137,144 | 2,279 |
| set / stable | 100,000 | remove-miss-32 | 1,652,452 | 1,654,731 | 2,279 | 1,556,653 | 1,558,932 | 2,279 |
| set / retained | 100,000 | take-miss-32 | 1,230,416 | 1,232,695 | 2,279 | 1,135,075 | 1,137,354 | 2,279 |
| set / stable | 100,000 | take-miss-32 | 1,652,662 | 1,654,941 | 2,279 | 1,556,863 | 1,559,142 | 2,279 |
| set / retained | 100,000 | try-extend-new-32 | 2,728,053 | 2,728,511 | 458 | 2,632,567 | 2,633,025 | 458 |
| set / stable | 100,000 | try-extend-new-32 | 3,229,184 | 3,396,548 | 167,364 | 3,133,251 | 3,300,615 | 167,364 |
| set / stable | 100,000 | try-next-prefix-32 | 311,650 | 311,799 | 149 | 218,873 | 219,022 | 149 |
| set / retained | 100,000 | try-next-reverse-prefix-32 | 565,771 | 565,871 | 100 | 473,452 | 473,552 | 100 |
| set / stable | 100,000 | try-next-reverse-prefix-32 | 419,798 | 419,898 | 100 | 327,021 | 327,121 | 100 |
| set / stable | 100,000 | union-half-overlap-bounded | 12,869,685,602 | 12,876,513,987 | 6,828,385 | 12,850,882,734 | 12,857,711,119 | 6,828,385 |

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

| Reference | Collection / placement | Size | Metric | Old | New | Delta |
|---|---|---:|---|---:|---:|---:|
| baseline | map / retained | 100 | counter.allocated_block_bytes | 32,000 | 32,256 | 256 |
| baseline | map / retained | 100 | counter.allocated_blocks | 27 | 25 | -2 |
| baseline | map / retained | 100 | counter.group_reserved_bytes | 13,312 | 8,192 | -5,120 |
| baseline | map / retained | 100 | counter.pool_reserved_bytes | 0 | 4,096 | 4,096 |
| baseline | map / retained | 100 | counter.private_slot_bytes | 0 | 2,752 | 2,752 |
| baseline | map / retained | 100 | counter.private_slots | 0 | 4 | 4 |
| baseline | map / retained | 10,000 | counter.allocated_block_bytes | 750,848 | 660,992 | -89,856 |
| baseline | map / retained | 10,000 | counter.allocated_blocks | 937 | 574 | -363 |
| baseline | map / retained | 10,000 | counter.group_reserved_bytes | 788,480 | 291,840 | -496,640 |
| baseline | map / retained | 10,000 | counter.pool_reserved_bytes | 0 | 376,832 | 376,832 |
| baseline | map / retained | 10,000 | counter.private_slot_bytes | 0 | 313,728 | 313,728 |
| baseline | map / retained | 10,000 | counter.private_slots | 0 | 456 | 456 |
| baseline | map / retained | 100,000 | capacity.total_capacity_bytes | 24,510,464 | 23,461,888 | -1,048,576 |
| baseline | map / retained | 100,000 | capacity.wasm_capacity_bytes | 24,444,928 | 23,396,352 | -1,048,576 |
| baseline | map / retained | 100,000 | counter.allocated_block_bytes | 7,108,864 | 6,193,664 | -915,200 |
| baseline | map / retained | 100,000 | counter.allocated_blocks | 9,025 | 5,444 | -3,581 |
| baseline | map / retained | 100,000 | counter.arenas | 7 | 6 | -1 |
| baseline | map / retained | 100,000 | counter.group_reserved_bytes | 7,145,472 | 2,556,928 | -4,588,544 |
| baseline | map / retained | 100,000 | counter.pool_reserved_bytes | 0 | 3,670,016 | 3,670,016 |
| baseline | map / retained | 100,000 | counter.private_slot_bytes | 0 | 3,080,864 | 3,080,864 |
| baseline | map / retained | 100,000 | counter.private_slots | 0 | 4,478 | 4,478 |
| baseline | map / retained | 100,000 | counter.retained_exposed_bytes | 7,619,072 | 6,570,496 | -1,048,576 |
| baseline | map / retained | 100,000 | counter.store_exposed_bytes | 7,684,608 | 6,636,032 | -1,048,576 |
| baseline | map / retained | 100,000 | counter.store_logical_high_water_bytes | 7,619,584 | 6,571,008 | -1,048,576 |
| baseline | map / stable | 100 | counter.allocated_block_bytes | 32,000 | 32,256 | 256 |
| baseline | map / stable | 100 | counter.allocated_blocks | 27 | 25 | -2 |
| baseline | map / stable | 100 | counter.group_reserved_bytes | 13,312 | 8,192 | -5,120 |
| baseline | map / stable | 100 | counter.pool_reserved_bytes | 0 | 4,096 | 4,096 |
| baseline | map / stable | 100 | counter.private_slot_bytes | 0 | 2,752 | 2,752 |
| baseline | map / stable | 100 | counter.private_slots | 0 | 4 | 4 |
| baseline | map / stable | 10,000 | counter.allocated_block_bytes | 750,848 | 660,992 | -89,856 |
| baseline | map / stable | 10,000 | counter.allocated_blocks | 937 | 574 | -363 |
| baseline | map / stable | 10,000 | counter.group_reserved_bytes | 788,480 | 291,840 | -496,640 |
| baseline | map / stable | 10,000 | counter.pool_reserved_bytes | 0 | 376,832 | 376,832 |
| baseline | map / stable | 10,000 | counter.private_slot_bytes | 0 | 313,728 | 313,728 |
| baseline | map / stable | 10,000 | counter.private_slots | 0 | 456 | 456 |
| baseline | map / stable | 100,000 | capacity.stable_capacity_bytes | 7,667,712 | 6,619,136 | -1,048,576 |
| baseline | map / stable | 100,000 | capacity.total_capacity_bytes | 25,821,184 | 24,772,608 | -1,048,576 |
| baseline | map / stable | 100,000 | counter.allocated_block_bytes | 7,108,864 | 6,193,664 | -915,200 |
| baseline | map / stable | 100,000 | counter.allocated_blocks | 9,025 | 5,444 | -3,581 |
| baseline | map / stable | 100,000 | counter.arenas | 8 | 7 | -1 |
| baseline | map / stable | 100,000 | counter.group_reserved_bytes | 7,145,472 | 2,556,928 | -4,588,544 |
| baseline | map / stable | 100,000 | counter.pool_reserved_bytes | 0 | 3,670,016 | 3,670,016 |
| baseline | map / stable | 100,000 | counter.private_slot_bytes | 0 | 3,080,864 | 3,080,864 |
| baseline | map / stable | 100,000 | counter.private_slots | 0 | 4,478 | 4,478 |
| baseline | map / stable | 100,000 | counter.stable_capacity_bytes | 7,667,712 | 6,619,136 | -1,048,576 |
| baseline | map / stable | 100,000 | counter.store_exposed_bytes | 8,995,328 | 7,946,752 | -1,048,576 |
| baseline | map / stable | 100,000 | counter.store_logical_high_water_bytes | 8,946,688 | 7,898,112 | -1,048,576 |
| baseline | node-store / retained | 100 | counter.allocated_block_bytes | 34,048 | 33,280 | -768 |
| baseline | node-store / retained | 100 | counter.allocated_blocks | 31 | 28 | -3 |
| baseline | node-store / retained | 100 | counter.group_reserved_bytes | 13,312 | 8,192 | -5,120 |
| baseline | node-store / retained | 100 | counter.pool_reserved_bytes | 0 | 4,096 | 4,096 |
| baseline | node-store / retained | 100 | counter.private_slot_bytes | 0 | 3,440 | 3,440 |
| baseline | node-store / retained | 100 | counter.private_slots | 0 | 5 | 5 |
| baseline | node-store / retained | 10,000 | capacity.total_capacity_bytes | 19,267,584 | 18,219,008 | -1,048,576 |
| baseline | node-store / retained | 10,000 | capacity.wasm_capacity_bytes | 19,202,048 | 18,153,472 | -1,048,576 |
| baseline | node-store / retained | 10,000 | counter.allocated_block_bytes | 1,020,160 | 894,464 | -125,696 |
| baseline | node-store / retained | 10,000 | counter.allocated_blocks | 1,276 | 779 | -497 |
| baseline | node-store / retained | 10,000 | counter.arenas | 2 | 1 | -1 |
| baseline | node-store / retained | 10,000 | counter.group_reserved_bytes | 1,050,624 | 377,856 | -672,768 |
| baseline | node-store / retained | 10,000 | counter.pool_reserved_bytes | 0 | 512,000 | 512,000 |
| baseline | node-store / retained | 10,000 | counter.private_slot_bytes | 0 | 428,624 | 428,624 |
| baseline | node-store / retained | 10,000 | counter.private_slots | 0 | 623 | 623 |
| baseline | node-store / retained | 10,000 | counter.retained_exposed_bytes | 2,376,192 | 1,327,616 | -1,048,576 |
| baseline | node-store / retained | 10,000 | counter.store_exposed_bytes | 2,441,728 | 1,393,152 | -1,048,576 |
| baseline | node-store / retained | 10,000 | counter.store_logical_high_water_bytes | 2,376,704 | 1,328,128 | -1,048,576 |
| baseline | node-store / retained | 100,000 | capacity.total_capacity_bytes | 27,656,192 | 26,607,616 | -1,048,576 |
| baseline | node-store / retained | 100,000 | capacity.wasm_capacity_bytes | 27,590,656 | 26,542,080 | -1,048,576 |
| baseline | node-store / retained | 100,000 | counter.allocated_block_bytes | 10,016,512 | 8,738,816 | -1,277,696 |
| baseline | node-store / retained | 100,000 | counter.allocated_blocks | 12,613 | 7,616 | -4,997 |
| baseline | node-store / retained | 100,000 | counter.arenas | 10 | 9 | -1 |
| baseline | node-store / retained | 100,000 | counter.group_reserved_bytes | 10,029,056 | 3,671,040 | -6,358,016 |
| baseline | node-store / retained | 100,000 | counter.pool_reserved_bytes | 0 | 5,120,000 | 5,120,000 |
| baseline | node-store / retained | 100,000 | counter.private_slot_bytes | 0 | 4,298,624 | 4,298,624 |
| baseline | node-store / retained | 100,000 | counter.private_slots | 0 | 6,248 | 6,248 |
| baseline | node-store / retained | 100,000 | counter.retained_exposed_bytes | 10,764,800 | 9,716,224 | -1,048,576 |
| baseline | node-store / retained | 100,000 | counter.store_exposed_bytes | 10,830,336 | 9,781,760 | -1,048,576 |
| baseline | node-store / retained | 100,000 | counter.store_logical_high_water_bytes | 10,765,312 | 9,716,736 | -1,048,576 |
| baseline | node-store / stable | 100 | counter.allocated_block_bytes | 34,048 | 33,280 | -768 |
| baseline | node-store / stable | 100 | counter.allocated_blocks | 31 | 28 | -3 |
| baseline | node-store / stable | 100 | counter.group_reserved_bytes | 13,312 | 8,192 | -5,120 |
| baseline | node-store / stable | 100 | counter.pool_reserved_bytes | 0 | 4,096 | 4,096 |
| baseline | node-store / stable | 100 | counter.private_slot_bytes | 0 | 3,440 | 3,440 |
| baseline | node-store / stable | 100 | counter.private_slots | 0 | 5 | 5 |
| baseline | node-store / stable | 10,000 | capacity.stable_capacity_bytes | 2,424,832 | 1,376,256 | -1,048,576 |
| baseline | node-store / stable | 10,000 | capacity.total_capacity_bytes | 20,578,304 | 19,529,728 | -1,048,576 |
| baseline | node-store / stable | 10,000 | counter.allocated_block_bytes | 1,020,160 | 894,464 | -125,696 |
| baseline | node-store / stable | 10,000 | counter.allocated_blocks | 1,276 | 779 | -497 |
| baseline | node-store / stable | 10,000 | counter.arenas | 3 | 2 | -1 |
| baseline | node-store / stable | 10,000 | counter.group_reserved_bytes | 1,050,624 | 377,856 | -672,768 |
| baseline | node-store / stable | 10,000 | counter.pool_reserved_bytes | 0 | 512,000 | 512,000 |
| baseline | node-store / stable | 10,000 | counter.private_slot_bytes | 0 | 428,624 | 428,624 |
| baseline | node-store / stable | 10,000 | counter.private_slots | 0 | 623 | 623 |
| baseline | node-store / stable | 10,000 | counter.stable_capacity_bytes | 2,424,832 | 1,376,256 | -1,048,576 |
| baseline | node-store / stable | 10,000 | counter.store_exposed_bytes | 3,752,448 | 2,703,872 | -1,048,576 |
| baseline | node-store / stable | 10,000 | counter.store_logical_high_water_bytes | 3,703,808 | 2,655,232 | -1,048,576 |
| baseline | node-store / stable | 100,000 | capacity.stable_capacity_bytes | 10,813,440 | 9,764,864 | -1,048,576 |
| baseline | node-store / stable | 100,000 | capacity.total_capacity_bytes | 28,966,912 | 27,918,336 | -1,048,576 |
| baseline | node-store / stable | 100,000 | counter.allocated_block_bytes | 10,016,512 | 8,738,816 | -1,277,696 |
| baseline | node-store / stable | 100,000 | counter.allocated_blocks | 12,613 | 7,616 | -4,997 |
| baseline | node-store / stable | 100,000 | counter.arenas | 11 | 10 | -1 |
| baseline | node-store / stable | 100,000 | counter.group_reserved_bytes | 10,029,056 | 3,671,040 | -6,358,016 |
| baseline | node-store / stable | 100,000 | counter.pool_reserved_bytes | 0 | 5,120,000 | 5,120,000 |
| baseline | node-store / stable | 100,000 | counter.private_slot_bytes | 0 | 4,298,624 | 4,298,624 |
| baseline | node-store / stable | 100,000 | counter.private_slots | 0 | 6,248 | 6,248 |
| baseline | node-store / stable | 100,000 | counter.stable_capacity_bytes | 10,813,440 | 9,764,864 | -1,048,576 |
| baseline | node-store / stable | 100,000 | counter.store_exposed_bytes | 12,141,056 | 11,092,480 | -1,048,576 |
| baseline | node-store / stable | 100,000 | counter.store_logical_high_water_bytes | 12,092,416 | 11,043,840 | -1,048,576 |
| baseline | set / retained | 100 | counter.allocated_block_bytes | 29,696 | 29,952 | 256 |
| baseline | set / retained | 100 | counter.allocated_blocks | 23 | 21 | -2 |
| baseline | set / retained | 100 | counter.group_reserved_bytes | 10,240 | 5,120 | -5,120 |
| baseline | set / retained | 100 | counter.pool_reserved_bytes | 0 | 4,096 | 4,096 |
| baseline | set / retained | 100 | counter.private_slot_bytes | 0 | 2,752 | 2,752 |
| baseline | set / retained | 100 | counter.private_slots | 0 | 4 | 4 |
| baseline | set / retained | 10,000 | counter.allocated_block_bytes | 491,520 | 402,688 | -88,832 |
| baseline | set / retained | 10,000 | counter.allocated_blocks | 459 | 112 | -347 |
| baseline | set / retained | 10,000 | counter.group_reserved_bytes | 526,336 | 25,600 | -500,736 |
| baseline | set / retained | 10,000 | counter.pool_reserved_bytes | 0 | 356,352 | 356,352 |
| baseline | set / retained | 10,000 | counter.private_slot_bytes | 0 | 299,280 | 299,280 |
| baseline | set / retained | 10,000 | counter.private_slots | 0 | 435 | 435 |
| baseline | set / retained | 100,000 | capacity.total_capacity_bytes | 22,413,312 | 21,364,736 | -1,048,576 |
| baseline | set / retained | 100,000 | capacity.wasm_capacity_bytes | 22,347,776 | 21,299,200 | -1,048,576 |
| baseline | set / retained | 100,000 | counter.allocated_block_bytes | 4,746,240 | 3,839,232 | -907,008 |
| baseline | set / retained | 100,000 | counter.allocated_blocks | 4,497 | 951 | -3,546 |
| baseline | set / retained | 100,000 | counter.arenas | 5 | 4 | -1 |
| baseline | set / retained | 100,000 | counter.group_reserved_bytes | 4,786,176 | 197,632 | -4,588,544 |
| baseline | set / retained | 100,000 | counter.pool_reserved_bytes | 0 | 3,633,152 | 3,633,152 |
| baseline | set / retained | 100,000 | counter.private_slot_bytes | 0 | 3,050,592 | 3,050,592 |
| baseline | set / retained | 100,000 | counter.private_slots | 0 | 4,434 | 4,434 |
| baseline | set / retained | 100,000 | counter.retained_exposed_bytes | 5,521,920 | 4,473,344 | -1,048,576 |
| baseline | set / retained | 100,000 | counter.store_exposed_bytes | 5,587,456 | 4,538,880 | -1,048,576 |
| baseline | set / retained | 100,000 | counter.store_logical_high_water_bytes | 5,522,432 | 4,473,856 | -1,048,576 |
| baseline | set / stable | 100 | counter.allocated_block_bytes | 29,696 | 29,952 | 256 |
| baseline | set / stable | 100 | counter.allocated_blocks | 23 | 21 | -2 |
| baseline | set / stable | 100 | counter.group_reserved_bytes | 10,240 | 5,120 | -5,120 |
| baseline | set / stable | 100 | counter.pool_reserved_bytes | 0 | 4,096 | 4,096 |
| baseline | set / stable | 100 | counter.private_slot_bytes | 0 | 2,752 | 2,752 |
| baseline | set / stable | 100 | counter.private_slots | 0 | 4 | 4 |
| baseline | set / stable | 10,000 | counter.allocated_block_bytes | 491,520 | 402,688 | -88,832 |
| baseline | set / stable | 10,000 | counter.allocated_blocks | 459 | 112 | -347 |
| baseline | set / stable | 10,000 | counter.group_reserved_bytes | 526,336 | 25,600 | -500,736 |
| baseline | set / stable | 10,000 | counter.pool_reserved_bytes | 0 | 356,352 | 356,352 |
| baseline | set / stable | 10,000 | counter.private_slot_bytes | 0 | 299,280 | 299,280 |
| baseline | set / stable | 10,000 | counter.private_slots | 0 | 435 | 435 |
| baseline | set / stable | 100,000 | capacity.stable_capacity_bytes | 5,570,560 | 4,521,984 | -1,048,576 |
| baseline | set / stable | 100,000 | capacity.total_capacity_bytes | 23,724,032 | 22,675,456 | -1,048,576 |
| baseline | set / stable | 100,000 | counter.allocated_block_bytes | 4,746,240 | 3,839,232 | -907,008 |
| baseline | set / stable | 100,000 | counter.allocated_blocks | 4,497 | 951 | -3,546 |
| baseline | set / stable | 100,000 | counter.arenas | 6 | 5 | -1 |
| baseline | set / stable | 100,000 | counter.group_reserved_bytes | 4,786,176 | 197,632 | -4,588,544 |
| baseline | set / stable | 100,000 | counter.pool_reserved_bytes | 0 | 3,633,152 | 3,633,152 |
| baseline | set / stable | 100,000 | counter.private_slot_bytes | 0 | 3,050,592 | 3,050,592 |
| baseline | set / stable | 100,000 | counter.private_slots | 0 | 4,434 | 4,434 |
| baseline | set / stable | 100,000 | counter.stable_capacity_bytes | 5,570,560 | 4,521,984 | -1,048,576 |
| baseline | set / stable | 100,000 | counter.store_exposed_bytes | 6,898,176 | 5,849,600 | -1,048,576 |
| baseline | set / stable | 100,000 | counter.store_logical_high_water_bytes | 6,849,536 | 5,800,960 | -1,048,576 |

186 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-pooled-leaves/comparison/summary.json) — `83f45bbb3c7d7a21f35b924a26d5100f3f0ed9e3e9378b82b8bbd4aa151fcdf2`
- [instructions.csv](../../../../bench/results/2026-10-17-pooled-leaves/comparison/instructions.csv) — `4460af6ea3caca7aa74640b775d29623b58564e0710f4c946dd12656f5f3e725`
- [population-memory.csv](../../../../bench/results/2026-10-17-pooled-leaves/comparison/population-memory.csv) — `38e582ef640fa5b32de099c8579cddbedbc18e4c758080ec9b24e7f144b75f57`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-pooled-leaves/comparison/journal-cleanup.json) — `da5a71c74d39e8403b3bd4a489599f5c9283f3478f2382354363f1a0b1f36d73`
- [plan.json](../../../../bench/results/2026-10-17-pooled-leaves/plan.json) — `3c30ec12202fba31dc2caa052b155af5a76656edbe085765e5103686c076834a`
- [execution.json](../../../../bench/results/2026-10-17-pooled-leaves/execution.json) — `4d538a40cb7bacd6505b625b3a6a17cfe659521961e68a3db886fa74905cd5cd`
- [candidate-run.json](../../../../bench/results/2026-10-17-pooled-leaves/candidate-run.json) — `8c9d73d9387e4bb51bb398de9a057c713185928b08974e0966628f9c443b5ee9`
- [source-manifest.json](../../../../bench/results/2026-10-17-pooled-leaves/source-manifest.json) — `b99cd1f9cf3266fc633ee001de14d2195edee2f89dd140f2687b46412796646c`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-pooled-leaves/compiler-input-audit.json) — `7d85066631ff08acf57765077f0451a1368a0457626aaec295541360bb029e4d`
- [candidate.json](../../../../bench/results/2026-10-17-pooled-leaves/candidate-inputs/candidate.json) — `4fb3e18e322b174412dd30406a61037e99f97c2af1b65979f21f857106a95076`
- [points-comparison.json](points-comparison.json) — `558d52d5bb8f62864c8c9ae6aaea26504e80a548ab747cb0ed68150b3e2a1c95`
- [api.json](../../../../bench/results/2026-10-16-234007/merged/api.json) — `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-retained/results.json) — `981d51e763e661c8ec420162c77b81a5022d69a7a66afd4f6bba9e5cf241c815`
- [results.json](points/new-retained/results.json) — `3cc83f35857f032bf65854aa40a712f4369e639d1aaee9a818b3f8c1dc76673b`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-stable/results.json) — `332b05bc23df136599b2b610c879fa2e75591f4093ce5f34cbbd6b30ac5a1e59`
- [results.json](points/new-stable/results.json) — `0227964ccb4193d35e455086673598948f75a497aae37ee6b9355a0e7a917fcf`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
