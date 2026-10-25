# Sequence header standalone screen

One trial for each of 18 complete collection/placement/size cohorts, against the accepted 234007 three-trial baseline. This exploratory screen is not final combined qualification. The source derives the end position instead of persisting it, shrinking the header from 64 to 56 bytes.

492 of 588 body rows improve; 96 are unchanged; no body or inner regression. All 342 population-memory rows are unchanged. 47 focused native executions passed. Map was unchanged and its point suite was not rerun.

Read cases use immutable Store access inside update `api_measure`; these are update-execution read costs, not actual query costs. Body excludes Candid transport and the host oracle; inner additionally excludes scope entry/exit.

| Collection | Placement | Entries | Operation | Old body | New body | Change | Old inner | New inner |
|---|---|---:|---|---:|---:|---:|---:|---:|
| append-log | retained | 100 | populate | 724,000 | 673,887 | -6.922% | 628,527 | 578,414 |
| append-log | retained | 10000 | populate | 58,030,860 | 52,978,607 | -8.706% | 56,121,334 | 51,069,081 |
| append-log | retained | 100000 | append_single | 350,565 | 350,046 | -0.148% | 254,951 | 254,432 |
| append-log | retained | 100000 | get_hit_batch32 | 1,409,397 | 1,407,925 | -0.104% | 1,317,196 | 1,315,724 |
| append-log | retained | 100000 | populate | 610,370,525 | 559,845,992 | -8.278% | 591,657,233 | 541,132,700 |
| append-log | stable | 100 | populate | 850,249 | 809,064 | -4.844% | 754,446 | 713,261 |
| append-log | stable | 10000 | populate | 57,234,249 | 53,082,887 | -7.253% | 55,318,123 | 51,166,761 |
| append-log | stable | 100000 | append_single | 511,346 | 430,920 | -15.728% | 415,402 | 334,976 |
| append-log | stable | 100000 | get_hit_batch32 | 923,044 | 921,572 | -0.159% | 830,513 | 829,041 |
| append-log | stable | 100000 | populate | 610,439,960 | 568,924,709 | -6.801% | 591,661,988 | 550,146,737 |
| deque | retained | 100 | populate | 703,423 | 653,310 | -7.124% | 608,130 | 558,017 |
| deque | retained | 10000 | populate | 56,547,449 | 51,495,196 | -8.935% | 54,639,071 | 49,586,818 |
| deque | retained | 100000 | get_hit_batch32 | 1,408,447 | 1,406,975 | -0.105% | 1,316,246 | 1,314,774 |
| deque | retained | 100000 | pop_back_single | 269,980 | 269,641 | -0.126% | 174,413 | 174,074 |
| deque | retained | 100000 | populate | 595,593,508 | 545,068,975 | -8.483% | 576,890,164 | 526,365,631 |
| deque | retained | 100000 | push_back_single | 349,721 | 349,202 | -0.148% | 254,154 | 253,635 |
| deque | stable | 100 | populate | 829,639 | 788,454 | -4.964% | 734,016 | 692,831 |
| deque | stable | 10000 | populate | 55,750,801 | 51,599,439 | -7.446% | 53,835,823 | 49,684,461 |
| deque | stable | 100000 | get_hit_batch32 | 922,094 | 920,622 | -0.160% | 829,563 | 828,091 |
| deque | stable | 100000 | pop_back_single | 350,958 | 270,712 | -22.865% | 255,061 | 174,815 |
| deque | stable | 100000 | populate | 595,662,906 | 554,147,655 | -6.970% | 576,894,882 | 535,379,631 |
| deque | stable | 100000 | push_back_single | 510,502 | 430,076 | -15.754% | 414,605 | 334,179 |
| history-ring | retained | 100 | populate | 652,934 | 602,392 | -7.741% | 557,459 | 506,917 |
| history-ring | retained | 10000 | populate | 50,911,845 | 45,813,062 | -10.015% | 49,002,279 | 43,903,496 |
| history-ring | retained | 100000 | get_hit_batch32 | 1,408,755 | 1,407,283 | -0.104% | 1,316,554 | 1,315,082 |
| history-ring | retained | 100000 | populate | 539,179,245 | 488,189,125 | -9.457% | 520,465,561 | 469,475,441 |
| history-ring | stable | 100 | populate | 779,183 | 737,569 | -5.341% | 683,378 | 641,764 |
| history-ring | stable | 10000 | populate | 50,115,234 | 45,917,342 | -8.376% | 48,199,068 | 44,001,176 |
| history-ring | stable | 100000 | get_hit_batch32 | 922,402 | 920,930 | -0.160% | 829,871 | 828,399 |
| history-ring | stable | 100000 | populate | 539,248,680 | 497,267,842 | -7.785% | 520,470,316 | 478,489,478 |

Evidence: [frozen candidate](candidate.json), [native tests](native-sequence.log), [complete instruction comparison](../../../../bench/results/2026-10-17-sequence-header/comparison/instructions.csv), [summary and receipts](../../../../bench/results/2026-10-17-sequence-header/comparison/summary.json).

Selected for combined qualification; no claim that standalone gains add independently to other candidates.
