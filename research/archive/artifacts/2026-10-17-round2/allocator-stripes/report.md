# round2-allocator-stripes

**14-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **Standalone format10 predecessor metadata stripes and delayed arena metadata reservation against d8635bf; other round2 candidates absent**. 564-case one-trial allocator screen plus312 three-trial100k Map points; not full qualification Base commit: `d8635bfe951e98561d0b25703155a030d6e7054d`.

The gate has 564 cases and 564 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 476 / 88 / 0 | 476 / 88 / 0 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 657,306 | 657,304 | -2 | 571,841 | 571,839 | -2 |
| map / retained | 100,000 | lookup-hit position median | 388,999 | 388,997 | -2 | 303,364 | 303,362 | -2 |
| map / retained | 100,000 | lookup-miss position median | 351,127 | 351,125 | -2 | 265,492 | 265,490 | -2 |
| map / stable | 100,000 | insert-new position median | 626,980 | 626,978 | -2 | 541,413 | 541,411 | -2 |
| map / stable | 100,000 | lookup-hit position median | 202,454.5 | 202,452.5 | -2 | 116,717.5 | 116,715.5 | -2 |
| map / stable | 100,000 | lookup-miss position median | 204,652 | 204,650 | -2 | 118,915 | 118,913 | -2 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 2,985,162 | 2,989,174 | 4,012 | 2,899,708 | 2,903,720 | 4,012 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,468,896 | 3,469,452 | 556 | 3,383,442 | 3,383,998 | 556 |
| map / retained | 100,000 | insert-new-batch32-scatter | 10,722,431 | 10,727,001 | 4,570 | 10,636,977 | 10,641,547 | 4,570 |
| map / retained | 100,000 | insert-new-rank-99999 | 620,489 | 620,487 | -2 | 535,024 | 535,022 | -2 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,007,716 | 1,008,272 | 556 | 922,251 | 922,807 | 556 |
| map / stable | 100,000 | insert-new-batch32-append | 3,503,035 | 3,506,310 | 3,275 | 3,417,479 | 3,420,754 | 3,275 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 3,989,708 | 3,990,256 | 548 | 3,904,152 | 3,904,700 | 548 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,282,531 | 10,286,356 | 3,825 | 10,196,975 | 10,200,800 | 3,825 |
| map / stable | 100,000 | insert-new-rank-99999 | 633,298 | 633,296 | -2 | 547,731 | 547,729 | -2 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,102,748 | 1,103,296 | 548 | 1,017,181 | 1,017,729 | 548 |

All point regressions in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 2,985,162 | 2,989,174 | 4,012 | 2,899,708 | 2,903,720 | 4,012 |
| map / stable | 100,000 | insert-new-batch32-append | 3,503,035 | 3,506,310 | 3,275 | 3,417,479 | 3,420,754 | 3,275 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,468,896 | 3,469,452 | 556 | 3,383,442 | 3,383,998 | 556 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 3,989,708 | 3,990,256 | 548 | 3,904,152 | 3,904,700 | 548 |
| map / retained | 100,000 | insert-new-batch32-scatter | 10,722,431 | 10,727,001 | 4,570 | 10,636,977 | 10,641,547 | 4,570 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,282,531 | 10,286,356 | 3,825 | 10,196,975 | 10,200,800 | 3,825 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,007,716 | 1,008,272 | 556 | 922,251 | 922,807 | 556 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,102,748 | 1,103,296 | 548 | 1,017,181 | 1,017,729 | 548 |

## All gate regressions against baseline in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| blob / retained | 100,000 | append_chunk16000 | 392,627 | 392,870 | 243 | 306,958 | 307,201 | 243 |
| blob / stable | 100,000 | append_chunk16000 | 715,063 | 715,635 | 572 | 629,172 | 629,744 | 572 |
| blob / retained | 100,000 | populate | 3,198,147 | 3,200,872 | 2,725 | 2,597,725 | 2,600,450 | 2,725 |
| blob / stable | 100,000 | populate | 3,975,951 | 3,978,204 | 2,253 | 3,373,633 | 3,375,886 | 2,253 |
| cell / retained | 10,000 | populate | 374,205 | 374,332 | 127 | 288,684 | 288,811 | 127 |
| cell / stable | 10,000 | populate | 533,897 | 534,024 | 127 | 448,040 | 448,167 | 127 |
| cell / retained | 10,000 | set_empty | 183,729 | 183,953 | 224 | 98,279 | 98,503 | 224 |
| cell / stable | 10,000 | set_empty | 344,103 | 344,327 | 224 | 258,431 | 258,655 | 224 |
| deque / retained | 100,000 | populate | 542,917,535 | 542,999,645 | 82,110 | 526,191,397 | 526,273,507 | 82,110 |
| deque / stable | 100,000 | populate | 551,973,483 | 552,054,443 | 80,960 | 535,203,833 | 535,284,793 | 80,960 |
| map / retained | 100,000 | copied | 5,047,622,491 | 5,056,625,904 | 9,003,413 | 5,047,534,824 | 5,056,538,237 | 9,003,413 |
| map / stable | 100,000 | copied | 6,069,056,155 | 6,076,999,640 | 7,943,485 | 6,068,968,127 | 6,076,911,612 | 7,943,485 |
| map / retained | 100,000 | copy_into_all_bounded1024 | 5,616,528,102 | 5,626,650,466 | 10,122,364 | 5,608,122,250 | 5,618,244,614 | 10,122,364 |
| map / stable | 100,000 | copy_into_all_bounded1024 | 6,214,051,879 | 6,223,114,093 | 9,062,214 | 6,205,612,805 | 6,214,675,019 | 9,062,214 |
| map / retained | 100,000 | extend_new32 | 2,952,001 | 2,952,557 | 556 | 2,866,227 | 2,866,783 | 556 |
| map / stable | 100,000 | extend_new32 | 3,445,625 | 3,446,173 | 548 | 3,359,512 | 3,360,060 | 548 |
| map / retained | 100,000 | filter_map_half | 2,564,209,644 | 2,568,787,345 | 4,577,701 | 2,564,121,977 | 2,568,699,678 | 4,577,701 |
| map / stable | 100,000 | filter_map_half | 3,072,867,250 | 3,076,914,291 | 4,047,041 | 3,072,779,222 | 3,076,826,263 | 4,047,041 |
| map / retained | 100,000 | filter_map_into_all_bounded1024 | 3,093,319,909 | 3,098,216,757 | 4,896,848 | 3,084,914,057 | 3,089,810,905 | 4,896,848 |
| map / stable | 100,000 | filter_map_into_all_bounded1024 | 3,166,167,047 | 3,170,533,013 | 4,365,966 | 3,157,727,973 | 3,162,093,939 | 4,365,966 |
| map / retained | 100,000 | from_iter | 5,048,591,536 | 5,057,594,950 | 9,003,414 | 5,048,503,832 | 5,057,507,246 | 9,003,414 |
| map / stable | 100,000 | from_iter | 6,066,206,662 | 6,074,150,148 | 7,943,486 | 6,066,118,608 | 6,074,062,094 | 7,943,486 |
| map / retained | 100,000 | new | 249,159 | 249,862 | 703 | 161,853 | 162,556 | 703 |
| map / stable | 100,000 | new | 406,806 | 407,387 | 581 | 319,164 | 319,745 | 581 |
| map / retained | 100,000 | populate | 6,913,799,844 | 6,944,182,362 | 30,382,518 | 6,896,742,736 | 6,927,125,254 | 30,382,518 |
| map / stable | 100,000 | populate | 7,732,830,228 | 7,762,565,253 | 29,735,025 | 7,715,703,283 | 7,745,438,308 | 29,735,025 |
| map / retained | 100,000 | retain_all_bounded1024 | 5,905,324,411 | 5,923,537,035 | 18,212,624 | 5,896,918,559 | 5,915,131,183 | 18,212,624 |
| map / stable | 100,000 | retain_all_bounded1024 | 6,680,700,104 | 6,698,054,152 | 17,354,048 | 6,672,261,030 | 6,689,615,078 | 17,354,048 |
| map / retained | 100,000 | try_extend_new32 | 2,958,636 | 2,959,192 | 556 | 2,872,862 | 2,873,418 | 556 |
| map / stable | 100,000 | try_extend_new32 | 3,452,035 | 3,452,583 | 548 | 3,365,922 | 3,366,470 | 548 |
| node-store / retained | 10,000 | insert-batch | 2,525,949 | 2,687,763 | 161,814 | 2,439,868 | 2,601,682 | 161,814 |
| node-store / stable | 10,000 | insert-batch | 2,952,933 | 3,114,655 | 161,722 | 2,866,496 | 3,028,218 | 161,722 |
| node-store / retained | 10,000 | insert-single | 866,074 | 1,027,363 | 161,289 | 779,621 | 940,910 | 161,289 |
| node-store / stable | 10,000 | insert-single | 956,360 | 1,117,565 | 161,205 | 869,672 | 1,030,877 | 161,205 |
| node-store / retained | 10,000 | populate | 540,342,848 | 541,112,762 | 769,914 | 538,624,983 | 539,394,897 | 769,914 |
| node-store / stable | 10,000 | populate | 639,676,226 | 640,448,611 | 772,385 | 637,954,084 | 638,726,469 | 772,385 |
| node-store / retained | 10,000 | remove-batch | 8,659,300 | 8,848,808 | 189,508 | 8,573,220 | 8,762,728 | 189,508 |
| node-store / stable | 10,000 | remove-batch | 9,619,405 | 9,808,495 | 189,090 | 9,532,997 | 9,722,087 | 189,090 |
| node-store / retained | 10,000 | remove-single | 1,110,268 | 1,111,265 | 997 | 1,024,188 | 1,025,185 | 997 |
| node-store / stable | 10,000 | remove-single | 1,226,041 | 1,227,032 | 991 | 1,139,586 | 1,140,577 | 991 |
| node-store / retained | 100,000 | insert-batch | 2,539,026 | 2,541,106 | 2,080 | 2,452,945 | 2,455,025 | 2,080 |
| node-store / stable | 100,000 | insert-batch | 3,038,968 | 3,040,792 | 1,824 | 2,952,317 | 2,954,141 | 1,824 |
| node-store / retained | 100,000 | insert-single | 856,512 | 857,068 | 556 | 770,079 | 770,635 | 556 |
| node-store / stable | 100,000 | insert-single | 954,516 | 955,064 | 548 | 867,723 | 868,271 | 548 |
| node-store / retained | 100,000 | populate | 5,531,583,088 | 5,538,842,762 | 7,259,674 | 5,514,758,516 | 5,522,018,190 | 7,259,674 |
| node-store / stable | 100,000 | populate | 6,569,082,926 | 6,572,193,763 | 3,110,837 | 6,552,203,736 | 6,555,314,573 | 3,110,837 |
| node-store / retained | 100,000 | remove-batch | 25,136,485 | 25,614,385 | 477,900 | 25,050,401 | 25,528,301 | 477,900 |
| node-store / stable | 100,000 | remove-batch | 23,803,037 | 24,266,953 | 463,916 | 23,716,725 | 24,180,641 | 463,916 |
| set / retained | 100,000 | clear-prefix-32 | 1,727,543 | 1,728,425 | 882 | 1,641,769 | 1,642,651 | 882 |
| set / stable | 100,000 | clear-prefix-32 | 2,024,746 | 2,025,460 | 714 | 1,938,633 | 1,939,347 | 714 |
| set / retained | 100,000 | copied-full | 5,159,879,543 | 5,164,729,014 | 4,849,471 | 5,159,791,887 | 5,164,641,358 | 4,849,471 |
| set / stable | 100,000 | copied-full | 6,206,829,416 | 6,211,144,880 | 4,315,464 | 6,206,741,399 | 6,211,056,863 | 4,315,464 |
| set / retained | 100,000 | copy-into-full-bounded | 5,361,515,687 | 5,366,683,999 | 5,168,312 | 5,353,109,846 | 5,358,278,158 | 5,168,312 |
| set / stable | 100,000 | copy-into-full-bounded | 6,152,362,405 | 6,156,596,947 | 4,234,542 | 6,143,923,331 | 6,148,157,873 | 4,234,542 |
| set / retained | 100,000 | difference-half-overlap | 2,608,384,730 | 2,610,692,559 | 2,307,829 | 2,608,296,970 | 2,610,604,799 | 2,307,829 |
| set / stable | 100,000 | difference-half-overlap | 3,132,412,708 | 3,134,454,789 | 2,042,081 | 3,132,324,587 | 3,134,366,668 | 2,042,081 |
| set / retained | 100,000 | difference-into-half-overlap-bounded | 3,519,273,545 | 3,521,500,243 | 2,226,698 | 3,510,867,693 | 3,513,094,391 | 2,226,698 |
| set / stable | 100,000 | difference-into-half-overlap-bounded | 4,837,347,918 | 4,839,308,423 | 1,960,505 | 4,828,908,844 | 4,830,869,349 | 1,960,505 |
| set / retained | 100,000 | extend-new-32 | 2,442,482 | 2,443,360 | 878 | 2,356,708 | 2,357,586 | 878 |
| set / stable | 100,000 | extend-new-32 | 2,941,897 | 2,942,687 | 790 | 2,855,784 | 2,856,574 | 790 |
| set / retained | 100,000 | from-iter-full | 4,998,512,803 | 5,003,282,275 | 4,769,472 | 4,998,425,130 | 5,003,194,602 | 4,769,472 |
| set / stable | 100,000 | from-iter-full | 6,041,302,383 | 6,045,537,848 | 4,235,465 | 6,041,214,371 | 6,045,449,836 | 4,235,465 |
| set / retained | 100,000 | insert-new-32 | 2,434,042 | 2,434,920 | 878 | 2,348,413 | 2,349,291 | 878 |
| set / stable | 100,000 | insert-new-32 | 2,933,468 | 2,934,258 | 790 | 2,847,489 | 2,848,279 | 790 |
| set / retained | 100,000 | intersection-half-overlap | 2,607,984,464 | 2,610,292,293 | 2,307,829 | 2,607,896,704 | 2,610,204,533 | 2,307,829 |
| set / stable | 100,000 | intersection-half-overlap | 3,132,043,748 | 3,134,085,829 | 2,042,081 | 3,131,955,627 | 3,133,997,708 | 2,042,081 |
| set / retained | 100,000 | intersection-into-half-overlap-bounded | 3,557,858,893 | 3,560,085,587 | 2,226,694 | 3,549,453,041 | 3,551,679,735 | 2,226,694 |
| set / stable | 100,000 | intersection-into-half-overlap-bounded | 4,875,787,831 | 4,877,748,332 | 1,960,501 | 4,867,348,757 | 4,869,309,258 | 1,960,501 |
| set / retained | 100,000 | new-empty | 261,525 | 262,338 | 813 | 174,250 | 175,063 | 813 |
| set / stable | 100,000 | new-empty | 416,360 | 416,943 | 583 | 328,762 | 329,345 | 583 |
| set / retained | 100,000 | pop-first-32 | 2,790,845 | 2,791,727 | 882 | 2,705,071 | 2,705,953 | 882 |
| set / stable | 100,000 | pop-first-32 | 3,338,872 | 3,339,586 | 714 | 3,252,759 | 3,253,473 | 714 |
| set / retained | 100,000 | pop-last-32 | 3,295,275 | 3,296,157 | 882 | 3,209,501 | 3,210,383 | 882 |
| set / stable | 100,000 | pop-last-32 | 3,887,984 | 3,888,698 | 714 | 3,801,871 | 3,802,585 | 714 |
| set / retained | 100,000 | populate | 6,058,995,120 | 6,086,895,688 | 27,900,568 | 6,042,196,308 | 6,070,096,876 | 27,900,568 |
| set / stable | 100,000 | populate | 7,129,006,609 | 7,156,613,275 | 27,606,666 | 7,112,164,585 | 7,139,771,251 | 27,606,666 |
| set / retained | 100,000 | remove-present-32 | 2,795,840 | 2,796,722 | 882 | 2,710,211 | 2,711,093 | 882 |
| set / stable | 100,000 | remove-present-32 | 3,343,878 | 3,344,592 | 714 | 3,257,899 | 3,258,613 | 714 |
| set / retained | 100,000 | retain-even-full-bounded | 5,125,126,994 | 5,147,757,413 | 22,630,419 | 5,116,721,153 | 5,139,351,572 | 22,630,419 |
| set / stable | 100,000 | retain-even-full-bounded | 5,907,750,469 | 5,930,140,501 | 22,390,032 | 5,899,311,395 | 5,921,701,427 | 22,390,032 |
| set / retained | 100,000 | take-present-32 | 2,804,192 | 2,805,074 | 882 | 2,718,563 | 2,719,445 | 882 |
| set / stable | 100,000 | take-present-32 | 3,352,230 | 3,352,944 | 714 | 3,266,251 | 3,266,965 | 714 |
| set / retained | 100,000 | try-extend-new-32 | 2,458,041 | 2,458,919 | 878 | 2,372,267 | 2,373,145 | 878 |
| set / stable | 100,000 | try-extend-new-32 | 2,957,456 | 2,958,246 | 790 | 2,871,343 | 2,872,133 | 790 |
| set / retained | 100,000 | union-half-overlap | 7,711,683,127 | 7,718,765,752 | 7,082,625 | 7,711,595,367 | 7,718,677,992 | 7,082,625 |
| set / stable | 100,000 | union-half-overlap | 9,340,325,421 | 9,346,609,043 | 6,283,622 | 9,340,237,300 | 9,346,520,922 | 6,283,622 |
| set / retained | 100,000 | union-half-overlap-bounded | 9,817,223,231 | 9,824,224,039 | 7,000,808 | 9,800,411,527 | 9,807,412,335 | 7,000,808 |
| set / stable | 100,000 | union-half-overlap-bounded | 11,717,536,591 | 11,723,737,951 | 6,201,360 | 11,700,658,443 | 11,706,859,803 | 6,201,360 |

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

| Reference | Collection / placement | Size | Metric | Old | New | Delta |
|---|---|---:|---|---:|---:|---:|
| baseline | blob / retained | 100,000 | capacity.total_capacity_bytes | 18,219,008 | 17,956,864 | -262,144 |
| baseline | blob / retained | 100,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | blob / retained | 100,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | blob / retained | 100,000 | counter.store_exposed_bytes | 1,393,152 | 1,139,200 | -253,952 |
| baseline | blob / retained | 100,000 | counter.store_logical_high_water_bytes | 1,328,128 | 1,074,176 | -253,952 |
| baseline | blob / stable | 100,000 | capacity.stable_capacity_bytes | 1,376,256 | 1,114,112 | -262,144 |
| baseline | blob / stable | 100,000 | capacity.total_capacity_bytes | 19,529,728 | 19,005,440 | -524,288 |
| baseline | blob / stable | 100,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | blob / stable | 100,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | blob / stable | 100,000 | counter.stable_capacity_bytes | 1,376,256 | 1,114,112 | -262,144 |
| baseline | blob / stable | 100,000 | counter.store_exposed_bytes | 2,703,872 | 2,187,776 | -516,096 |
| baseline | blob / stable | 100,000 | counter.store_logical_high_water_bytes | 2,655,232 | 2,147,328 | -507,904 |
| baseline | cell / retained | 10,000 | capacity.total_capacity_bytes | 18,219,008 | 17,956,864 | -262,144 |
| baseline | cell / retained | 10,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | cell / retained | 10,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | cell / retained | 10,000 | counter.store_exposed_bytes | 1,393,152 | 1,139,200 | -253,952 |
| baseline | cell / retained | 10,000 | counter.store_logical_high_water_bytes | 1,328,128 | 1,074,176 | -253,952 |
| baseline | cell / stable | 10,000 | capacity.stable_capacity_bytes | 1,376,256 | 1,114,112 | -262,144 |
| baseline | cell / stable | 10,000 | capacity.total_capacity_bytes | 19,529,728 | 19,005,440 | -524,288 |
| baseline | cell / stable | 10,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | cell / stable | 10,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | cell / stable | 10,000 | counter.stable_capacity_bytes | 1,376,256 | 1,114,112 | -262,144 |
| baseline | cell / stable | 10,000 | counter.store_exposed_bytes | 2,703,872 | 2,187,776 | -516,096 |
| baseline | cell / stable | 10,000 | counter.store_logical_high_water_bytes | 2,655,232 | 2,147,328 | -507,904 |
| baseline | deque / retained | 100,000 | capacity.total_capacity_bytes | 18,219,008 | 17,956,864 | -262,144 |
| baseline | deque / retained | 100,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | deque / retained | 100,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | deque / retained | 100,000 | counter.store_exposed_bytes | 1,393,152 | 1,139,200 | -253,952 |
| baseline | deque / retained | 100,000 | counter.store_logical_high_water_bytes | 1,328,128 | 1,074,176 | -253,952 |
| baseline | deque / stable | 100,000 | capacity.stable_capacity_bytes | 1,376,256 | 1,114,112 | -262,144 |
| baseline | deque / stable | 100,000 | capacity.total_capacity_bytes | 19,529,728 | 19,005,440 | -524,288 |
| baseline | deque / stable | 100,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | deque / stable | 100,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | deque / stable | 100,000 | counter.stable_capacity_bytes | 1,376,256 | 1,114,112 | -262,144 |
| baseline | deque / stable | 100,000 | counter.store_exposed_bytes | 2,703,872 | 2,187,776 | -516,096 |
| baseline | deque / stable | 100,000 | counter.store_logical_high_water_bytes | 2,655,232 | 2,147,328 | -507,904 |
| baseline | map / retained | 100,000 | capacity.total_capacity_bytes | 24,510,464 | 26,345,472 | 1,835,008 |
| baseline | map / retained | 100,000 | capacity.wasm_capacity_bytes | 24,444,928 | 26,279,936 | 1,835,008 |
| baseline | map / retained | 100,000 | counter.retained_exposed_bytes | 7,619,072 | 9,454,080 | 1,835,008 |
| baseline | map / retained | 100,000 | counter.store_exposed_bytes | 7,684,608 | 9,519,616 | 1,835,008 |
| baseline | map / retained | 100,000 | counter.store_logical_high_water_bytes | 7,619,584 | 9,454,592 | 1,835,008 |
| baseline | map / stable | 100,000 | capacity.stable_capacity_bytes | 7,667,712 | 9,502,720 | 1,835,008 |
| baseline | map / stable | 100,000 | capacity.total_capacity_bytes | 25,821,184 | 27,394,048 | 1,572,864 |
| baseline | map / stable | 100,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | map / stable | 100,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | map / stable | 100,000 | counter.stable_capacity_bytes | 7,667,712 | 9,502,720 | 1,835,008 |
| baseline | map / stable | 100,000 | counter.store_exposed_bytes | 8,995,328 | 10,576,384 | 1,581,056 |
| baseline | map / stable | 100,000 | counter.store_logical_high_water_bytes | 8,946,688 | 10,527,744 | 1,581,056 |
| baseline | node-store / retained | 10,000 | capacity.total_capacity_bytes | 19,267,584 | 21,102,592 | 1,835,008 |
| baseline | node-store / retained | 10,000 | capacity.wasm_capacity_bytes | 19,202,048 | 21,037,056 | 1,835,008 |
| baseline | node-store / retained | 10,000 | counter.retained_exposed_bytes | 2,376,192 | 4,211,200 | 1,835,008 |
| baseline | node-store / retained | 10,000 | counter.store_exposed_bytes | 2,441,728 | 4,276,736 | 1,835,008 |
| baseline | node-store / retained | 10,000 | counter.store_logical_high_water_bytes | 2,376,704 | 4,211,712 | 1,835,008 |
| baseline | node-store / retained | 100,000 | capacity.total_capacity_bytes | 27,656,192 | 29,491,200 | 1,835,008 |
| baseline | node-store / retained | 100,000 | capacity.wasm_capacity_bytes | 27,590,656 | 29,425,664 | 1,835,008 |
| baseline | node-store / retained | 100,000 | counter.retained_exposed_bytes | 10,764,800 | 12,599,808 | 1,835,008 |
| baseline | node-store / retained | 100,000 | counter.store_exposed_bytes | 10,830,336 | 12,665,344 | 1,835,008 |
| baseline | node-store / retained | 100,000 | counter.store_logical_high_water_bytes | 10,765,312 | 12,600,320 | 1,835,008 |
| baseline | node-store / stable | 10,000 | capacity.stable_capacity_bytes | 2,424,832 | 4,259,840 | 1,835,008 |
| baseline | node-store / stable | 10,000 | capacity.total_capacity_bytes | 20,578,304 | 22,151,168 | 1,572,864 |
| baseline | node-store / stable | 10,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | node-store / stable | 10,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | node-store / stable | 10,000 | counter.stable_capacity_bytes | 2,424,832 | 4,259,840 | 1,835,008 |
| baseline | node-store / stable | 10,000 | counter.store_exposed_bytes | 3,752,448 | 5,333,504 | 1,581,056 |
| baseline | node-store / stable | 10,000 | counter.store_logical_high_water_bytes | 3,703,808 | 5,284,864 | 1,581,056 |
| baseline | node-store / stable | 100,000 | capacity.stable_capacity_bytes | 10,813,440 | 12,648,448 | 1,835,008 |
| baseline | node-store / stable | 100,000 | capacity.total_capacity_bytes | 28,966,912 | 30,539,776 | 1,572,864 |
| baseline | node-store / stable | 100,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | node-store / stable | 100,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | node-store / stable | 100,000 | counter.stable_capacity_bytes | 10,813,440 | 12,648,448 | 1,835,008 |
| baseline | node-store / stable | 100,000 | counter.store_exposed_bytes | 12,141,056 | 13,722,112 | 1,581,056 |
| baseline | node-store / stable | 100,000 | counter.store_logical_high_water_bytes | 12,092,416 | 13,673,472 | 1,581,056 |
| baseline | set / retained | 100,000 | capacity.total_capacity_bytes | 22,413,312 | 24,248,320 | 1,835,008 |
| baseline | set / retained | 100,000 | capacity.wasm_capacity_bytes | 22,347,776 | 24,182,784 | 1,835,008 |
| baseline | set / retained | 100,000 | counter.retained_exposed_bytes | 5,521,920 | 7,356,928 | 1,835,008 |
| baseline | set / retained | 100,000 | counter.store_exposed_bytes | 5,587,456 | 7,422,464 | 1,835,008 |
| baseline | set / retained | 100,000 | counter.store_logical_high_water_bytes | 5,522,432 | 7,357,440 | 1,835,008 |
| baseline | set / stable | 100,000 | capacity.stable_capacity_bytes | 5,570,560 | 7,405,568 | 1,835,008 |
| baseline | set / stable | 100,000 | capacity.total_capacity_bytes | 23,724,032 | 25,296,896 | 1,572,864 |
| baseline | set / stable | 100,000 | capacity.wasm_capacity_bytes | 18,153,472 | 17,891,328 | -262,144 |
| baseline | set / stable | 100,000 | counter.retained_exposed_bytes | 1,327,616 | 1,073,664 | -253,952 |
| baseline | set / stable | 100,000 | counter.stable_capacity_bytes | 5,570,560 | 7,405,568 | 1,835,008 |
| baseline | set / stable | 100,000 | counter.store_exposed_bytes | 6,898,176 | 8,479,232 | 1,581,056 |
| baseline | set / stable | 100,000 | counter.store_logical_high_water_bytes | 6,849,536 | 8,430,592 | 1,581,056 |

182 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-round2-allocator-stripes/comparison/summary.json) — `3e28fdad4cdcda56d79e0cb096757108bfce62929f0ec027ac71dbce315b9733`
- [instructions.csv](../../../../bench/results/2026-10-17-round2-allocator-stripes/comparison/instructions.csv) — `e0c9fc4d0715727202d5ba0200017931ec776f46d21f6f8d4fbb146a3cebba72`
- [population-memory.csv](../../../../bench/results/2026-10-17-round2-allocator-stripes/comparison/population-memory.csv) — `204c26a17f7afe276e256be649df3f6af3ad6ac1deea867ea8be82a486ec0d89`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-round2-allocator-stripes/comparison/journal-cleanup.json) — `01eab9820f0fc2e4278889cdd6bca6d652823c3ace7edd4b9a30de2a905f8da3`
- [plan.json](../../../../bench/results/2026-10-17-round2-allocator-stripes/plan.json) — `7d0ba3cb9685dd4962e16711995ea408658d37c4e8d88f6d320f1ab9c350c6d9`
- [execution.json](../../../../bench/results/2026-10-17-round2-allocator-stripes/execution.json) — `6b987a873e22fe0ee43bbe6a7d5779c8f2d8a2d5c6df211c29e0351e1447cd04`
- [candidate-run.json](../../../../bench/results/2026-10-17-round2-allocator-stripes/candidate-run.json) — `4c3e5bbac924c8750a73c6c05e28edc34545da0ad4f3599d8ab0be9a70111dd1`
- [source-manifest.json](../../../../bench/results/2026-10-17-round2-allocator-stripes/source-manifest.json) — `1d3d7b11d021ebc1339bc13996a9b3326139a6f2bfab72ae134550757f947f73`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-round2-allocator-stripes/compiler-input-audit.json) — `25865cd2433fee3eb4090a479b2b7ddf424ccdf380d55c3aaa8d54d2d172eceb`
- [candidate.json](../../../../bench/results/2026-10-17-round2-allocator-stripes/candidate-inputs/candidate.json) — `e48246436bb644fc2fe5dff6de664938414b5bec08a96f84b6e204f3ed1dec27`
- [points-comparison.json](points-comparison.json) — `b5570bc4219c3af6512bb572d8d8f147f93de93dd858434f481ba2e3aa66d423`
- [api.json](../../../../bench/results/2026-10-17-005041/merged/api.json) — `3728d40d1ebe26763e3862278e0d406470abe1530689836ec342c056bed256bc`
- [results.json](../../2026-10-17-optimized-store/points/new-retained/results.json) — `7c134ed364fb0037f72968e9f557d6a9af96ac45a3e39e4a651262956c902a05`
- [results.json](points/new-retained/results.json) — `23629d549ca4b34229106a94374ccb789de1775864111b8611cd862ed6c988d6`
- [results.json](../../2026-10-17-optimized-store/points/new-stable/results.json) — `290d8a7e49bd72abbb00101eb89500a4b68b8a5afee1a5a2c8ddbd94657edc2d`
- [results.json](points/new-stable/results.json) — `292bca39d1f1995cbacc8cd7ac43df579d72556ef8187d820853146da7fda673`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
