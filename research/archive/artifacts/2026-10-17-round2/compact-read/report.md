# round2-compact-read

**22-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **Standalone immutable Read block cache stores admitted length/flags only, against d8635bf; inline-four andother candidates removed**. 892-case one-trial shared-cache screen plus312 three-trial100k Map points; not full qualification Base commit: `d8635bfe951e98561d0b25703155a030d6e7054d`.

The gate has 892 cases and 892 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 505 / 77 / 310 | 509 / 73 / 310 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 657,306 | 657,306 | 0 | 571,841 | 571,841 | 0 |
| map / retained | 100,000 | lookup-hit position median | 388,999 | 388,322 | -677 | 303,364 | 302,463 | -901 |
| map / retained | 100,000 | lookup-miss position median | 351,127 | 350,450 | -677 | 265,492 | 264,591 | -901 |
| map / stable | 100,000 | insert-new position median | 626,980 | 626,980 | 0 | 541,413 | 541,413 | 0 |
| map / stable | 100,000 | lookup-hit position median | 202,454.5 | 201,515.5 | -939 | 116,717.5 | 115,554.5 | -1,163 |
| map / stable | 100,000 | lookup-miss position median | 204,652 | 203,713 | -939 | 118,915 | 117,752 | -1,163 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 2,985,162 | 2,985,162 | 0 | 2,899,708 | 2,899,708 | 0 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,468,896 | 3,468,896 | 0 | 3,383,442 | 3,383,442 | 0 |
| map / retained | 100,000 | insert-new-batch32-scatter | 10,722,431 | 10,722,431 | 0 | 10,636,977 | 10,636,977 | 0 |
| map / retained | 100,000 | insert-new-rank-99999 | 620,489 | 620,489 | 0 | 535,024 | 535,024 | 0 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,007,716 | 1,007,716 | 0 | 922,251 | 922,251 | 0 |
| map / stable | 100,000 | insert-new-batch32-append | 3,503,035 | 3,503,035 | 0 | 3,417,479 | 3,417,479 | 0 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 3,989,708 | 3,989,708 | 0 | 3,904,152 | 3,904,152 | 0 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,282,531 | 10,282,531 | 0 | 10,196,975 | 10,196,975 | 0 |
| map / stable | 100,000 | insert-new-rank-99999 | 633,298 | 633,298 | 0 | 547,731 | 547,731 | 0 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,102,748 | 1,102,748 | 0 | 1,017,181 | 1,017,181 | 0 |

All point regressions in either interval

No rows regress in either measured interval.

## All gate regressions against baseline in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| blob / retained | 100 | append_byte | 183,227 | 183,390 | 163 | 97,822 | 97,985 | 163 |
| blob / stable | 100 | append_byte | 343,814 | 343,977 | 163 | 258,073 | 258,236 | 163 |
| blob / retained | 100 | append_chunk16000 | 392,608 | 392,893 | 285 | 306,938 | 307,223 | 285 |
| blob / stable | 100 | append_chunk16000 | 551,892 | 552,177 | 285 | 466,000 | 466,285 | 285 |
| blob / retained | 100 | append_empty | 94,046 | 94,074 | 28 | 9,004 | 9,032 | 28 |
| blob / stable | 100 | append_empty | 175,214 | 175,242 | 28 | 89,836 | 89,864 | 28 |
| blob / retained | 100 | finish | 175,470 | 175,498 | 28 | 90,428 | 90,456 | 28 |
| blob / stable | 100 | finish | 256,638 | 256,666 | 28 | 171,260 | 171,288 | 28 |
| blob / retained | 100 | finish_idempotent | 94,010 | 94,038 | 28 | 8,968 | 8,996 | 28 |
| blob / stable | 100 | finish_idempotent | 174,953 | 174,981 | 28 | 89,689 | 89,717 | 28 |
| blob / retained | 100 | populate | 382,468 | 382,652 | 184 | 296,953 | 297,137 | 184 |
| blob / stable | 100 | populate | 376,206 | 376,390 | 184 | 290,227 | 290,411 | 184 |
| cell / retained | 10,000 | edit_each_byte | 475,204 | 475,308 | 104 | 389,391 | 389,495 | 104 |
| cell / stable | 10,000 | edit_each_byte | 657,186 | 657,290 | 104 | 571,023 | 571,127 | 104 |
| cell / retained | 10,000 | populate | 374,205 | 374,267 | 62 | 288,684 | 288,746 | 62 |
| cell / stable | 10,000 | populate | 533,897 | 533,959 | 62 | 448,040 | 448,102 | 62 |
| cell / retained | 10,000 | replace_grow | 474,402 | 474,506 | 104 | 388,324 | 388,428 | 104 |
| cell / stable | 10,000 | replace_grow | 816,340 | 816,444 | 104 | 730,072 | 730,176 | 104 |
| cell / retained | 10,000 | replace_same_size | 473,478 | 473,582 | 104 | 387,400 | 387,504 | 104 |
| cell / stable | 10,000 | replace_same_size | 815,416 | 815,520 | 104 | 729,148 | 729,252 | 104 |
| cell / retained | 10,000 | set_empty | 183,729 | 183,757 | 28 | 98,279 | 98,307 | 28 |
| cell / stable | 10,000 | set_empty | 344,103 | 344,131 | 28 | 258,431 | 258,459 | 28 |
| cell / retained | 10,000 | set_grow | 371,750 | 371,833 | 83 | 285,672 | 285,755 | 83 |
| cell / stable | 10,000 | set_grow | 532,663 | 532,746 | 83 | 446,249 | 446,332 | 83 |
| cell / retained | 10,000 | set_same_size | 370,826 | 370,909 | 83 | 284,748 | 284,831 | 83 |
| cell / stable | 10,000 | set_same_size | 531,739 | 531,822 | 83 | 445,325 | 445,408 | 83 |
| cell / retained | 10,000 | set_shrink | 196,558 | 196,641 | 83 | 110,480 | 110,563 | 83 |
| cell / stable | 10,000 | set_shrink | 357,471 | 357,554 | 83 | 271,057 | 271,140 | 83 |
| deque / retained | 100,000 | pop_back_batch32 | 637,277 | 637,305 | 28 | 551,806 | 551,834 | 28 |
| deque / stable | 100,000 | pop_back_batch32 | 717,439 | 717,467 | 28 | 631,746 | 631,774 | 28 |
| deque / retained | 100,000 | pop_back_single | 258,973 | 259,001 | 28 | 173,502 | 173,530 | 28 |
| deque / stable | 100,000 | pop_back_single | 259,932 | 259,960 | 28 | 174,239 | 174,267 | 28 |
| deque / retained | 100,000 | pop_front_batch32 | 407,720 | 407,748 | 28 | 322,249 | 322,277 | 28 |
| deque / stable | 100,000 | pop_front_batch32 | 564,675 | 564,703 | 28 | 478,982 | 479,010 | 28 |
| deque / retained | 100,000 | pop_front_single | 179,274 | 179,302 | 28 | 93,803 | 93,831 | 28 |
| deque / stable | 100,000 | pop_front_single | 340,140 | 340,168 | 28 | 254,447 | 254,475 | 28 |
| deque / retained | 100,000 | populate | 542,917,535 | 542,923,023 | 5,488 | 526,191,397 | 526,196,885 | 5,488 |
| deque / stable | 100,000 | populate | 551,973,483 | 551,978,971 | 5,488 | 535,203,833 | 535,209,321 | 5,488 |
| deque / retained | 100,000 | push_back_batch32 | 639,043 | 639,071 | 28 | 553,572 | 553,600 | 28 |
| deque / stable | 100,000 | push_back_batch32 | 632,908 | 632,936 | 28 | 547,215 | 547,243 | 28 |
| deque / retained | 100,000 | push_back_single | 338,534 | 338,562 | 28 | 253,063 | 253,091 | 28 |
| deque / stable | 100,000 | push_back_single | 419,296 | 419,324 | 28 | 333,603 | 333,631 | 28 |
| deque / retained | 100,000 | push_front_batch32 | 573,429 | 573,457 | 28 | 487,958 | 487,986 | 28 |
| deque / stable | 100,000 | push_front_batch32 | 644,411 | 644,439 | 28 | 558,718 | 558,746 | 28 |
| deque / retained | 100,000 | push_front_single | 178,995 | 179,023 | 28 | 93,524 | 93,552 | 28 |
| deque / stable | 100,000 | push_front_single | 339,664 | 339,692 | 28 | 253,971 | 253,999 | 28 |
| deque / retained | 100,000 | truncate_front_budget256 | 364,907 | 364,935 | 28 | 279,436 | 279,464 | 28 |
| deque / stable | 100,000 | truncate_front_budget256 | 515,745 | 515,773 | 28 | 430,052 | 430,080 | 28 |
| deque / retained | 100,000 | truncate_front_budget32 | 272,556 | 272,584 | 28 | 187,085 | 187,113 | 28 |
| deque / stable | 100,000 | truncate_front_budget32 | 431,794 | 431,822 | 28 | 346,101 | 346,129 | 28 |
| deque / retained | 100,000 | truncate_front_single | 178,831 | 178,859 | 28 | 93,360 | 93,388 | 28 |
| deque / stable | 100,000 | truncate_front_single | 339,593 | 339,621 | 28 | 253,900 | 253,928 | 28 |
| map / stable | 100,000 | iter_rev_from_seek75_page32 | 281,881 | 282,188 | 307 | 195,848 | 196,022 | 174 |
| map / stable | 100,000 | reverse_cursor_keys_seek75_page32 | 268,874 | 269,903 | 1,029 | 182,841 | 183,737 | 896 |
| map / stable | 100,000 | reverse_cursor_values_seek75_page32 | 281,653 | 282,682 | 1,029 | 195,620 | 196,516 | 896 |
| map / stable | 100,000 | reverse_keys_try_next_seek75_page32 | 268,388 | 269,417 | 1,029 | 182,355 | 183,251 | 896 |
| map / stable | 100,000 | reverse_try_next_key_seek75_page32 | 268,378 | 269,407 | 1,029 | 182,345 | 183,241 | 896 |
| map / stable | 100,000 | reverse_try_next_seek75_page32 | 280,759 | 281,066 | 307 | 194,726 | 194,900 | 174 |
| map / stable | 100,000 | reverse_values_try_next_seek75_page32 | 280,622 | 281,651 | 1,029 | 194,589 | 195,485 | 896 |
| node-store / retained | 100,000 | scan-after-removed | 498,660 | 500,111 | 1,451 | 412,706 | 414,164 | 1,458 |
| node-store / retained | 100,000 | scan-middle | 568,345 | 576,181 | 7,836 | 482,520 | 490,283 | 7,763 |
| node-store / retained | 100,000 | scan-pages-256 | 133,658,256 | 134,610,948 | 952,692 | 133,572,206 | 134,524,908 | 952,702 |
| node-store / retained | 100,000 | scan-prefix | 320,033 | 326,638 | 6,605 | 234,208 | 240,740 | 6,532 |
| set / retained | 10,000 | iter-reverse-from-75pct-32 | 489,430 | 489,472 | 42 | 403,617 | 403,645 | 28 |
| set / stable | 10,000 | iter-reverse-from-75pct-32 | 264,289 | 264,306 | 17 | 178,374 | 178,140 | -234 |
| set / retained | 10,000 | iter-reverse-prefix-32 | 480,477 | 480,550 | 73 | 394,664 | 394,723 | 59 |
| set / stable | 10,000 | iter-reverse-prefix-32 | 254,552 | 254,600 | 48 | 168,637 | 168,434 | -203 |
| set / retained | 10,000 | last | 384,892 | 384,965 | 73 | 299,079 | 299,138 | 59 |
| set / stable | 10,000 | last | 238,183 | 238,231 | 48 | 152,268 | 152,065 | -203 |
| set / retained | 10,000 | range-reverse-middle-32 | 484,573 | 484,926 | 353 | 398,792 | 399,099 | 307 |
| set / stable | 10,000 | range-reverse-middle-32 | 259,699 | 259,760 | 61 | 173,553 | 173,594 | 41 |
| set / retained | 10,000 | read-page-reverse-middle-32 | 483,916 | 484,486 | 570 | 398,135 | 398,659 | 524 |
| set / stable | 10,000 | read-page-reverse-middle-32 | 259,042 | 259,320 | 278 | 172,896 | 173,154 | 258 |
| set / retained | 10,000 | try-next-reverse-prefix-32 | 479,318 | 479,391 | 73 | 393,505 | 393,564 | 59 |
| set / stable | 10,000 | try-next-reverse-prefix-32 | 253,393 | 253,441 | 48 | 167,478 | 167,275 | -203 |
| set / retained | 100,000 | range-reverse-middle-32 | 589,269 | 590,077 | 808 | 503,473 | 504,250 | 777 |
| set / retained | 100,000 | read-page-reverse-middle-32 | 588,768 | 589,696 | 928 | 502,987 | 503,869 | 882 |

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

418 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-round2-compact-read/comparison/summary.json) — `61882d2edd6c64d314d6430ee34a3665975a07c7aaa2ed2c2cec86e6a7afa097`
- [instructions.csv](../../../../bench/results/2026-10-17-round2-compact-read/comparison/instructions.csv) — `82563c2bfc5c16bd923a1d32704dc6ceea249d52d57811eb81385e340cfaac87`
- [population-memory.csv](../../../../bench/results/2026-10-17-round2-compact-read/comparison/population-memory.csv) — `531db8620d9190a743e14489c3a17d23c3286837c1dbfb0023aea31d4e6a5502`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-round2-compact-read/comparison/journal-cleanup.json) — `00c6de50e241b09ee7c053ae1f0605328a5f4495cead387e4ce9a33a11d8127c`
- [plan.json](../../../../bench/results/2026-10-17-round2-compact-read/plan.json) — `f50d5e5aedc67d28385f9b59404733f1eba451d06b75e4ae02ff080e7db04068`
- [execution.json](../../../../bench/results/2026-10-17-round2-compact-read/execution.json) — `543073d46fd77c59d70e8cec9a516c0eb968ac2e12ddeccd32753035f01a849f`
- [candidate-run.json](../../../../bench/results/2026-10-17-round2-compact-read/candidate-run.json) — `c4bd020f421630044b94f8aea5f0ac7f1249f747b321e9957a8fc67386324784`
- [source-manifest.json](../../../../bench/results/2026-10-17-round2-compact-read/source-manifest.json) — `012f557b480df612a5fd3efd381925ab7a17e4f219516b507abcd0543e616bf4`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-round2-compact-read/compiler-input-audit.json) — `6ddafe5228075d89007424b6b85aaa475a52e405e30cf47ccebf8fb2af875193`
- [candidate.json](../../../../bench/results/2026-10-17-round2-compact-read/candidate-inputs/candidate.json) — `6199409b216a74fc1435196551142e5d0028f957c1d8230f5cba1379ea98d257`
- [points-comparison.json](points-comparison.json) — `e8dd39aeb780380566d6f02e736b64ede2c9f880bee46830a1106b8815dcb67f`
- [api.json](../../../../bench/results/2026-10-17-005041/merged/api.json) — `3728d40d1ebe26763e3862278e0d406470abe1530689836ec342c056bed256bc`
- [results.json](../../2026-10-17-optimized-store/points/new-retained/results.json) — `7c134ed364fb0037f72968e9f557d6a9af96ac45a3e39e4a651262956c902a05`
- [results.json](points/new-retained/results.json) — `5ba6e294b79b6f235dd7a9e787d03983668ea08bc5698294991e39f144158946`
- [results.json](../../2026-10-17-optimized-store/points/new-stable/results.json) — `290d8a7e49bd72abbb00101eb89500a4b68b8a5afee1a5a2c8ddbd94657edc2d`
- [results.json](points/new-stable/results.json) — `6b895f842a13e8e443948325a15060126b7543db530fcf6691e218bf6d124a6f`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
