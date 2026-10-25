# Allocation-boundary and read-position diagnostics

## Same logical mutation gates on both Stores

Eight cases are the union of logical prefixes discovered within the bounded search (512 Map insertion probes, 512 sequence-push probes and 128 pop probes per binary; the 2,048-push ceiling was not reached) across the compared binaries; two additional cases explicitly test rotation and reuse after draining. Every binary replays every case. Body values are medians of three restored trials. Byte changes are net physical allocated-space changes, not allocator traffic or proof of a private B-tree split. A zero change may include slot allocation/reuse or equal allocation/free totals. Queue shares the Deque FIFO engine; roots contain both the Map and sequence.

The final sequence cases include positive net physical allocated-space growth. Net counters identify committed space changes, not the number of allocator actions or private structural events. Native pool tests separately qualify allocator correctness. No measured sequence case increased IC memory capacity; this does not qualify an IC `memory.grow` worst case.

| Structure | Logical case | Length before → after | Retained body before → after | Retained net bytes: before / after | Stable body before → after | Stable net bytes: before / after |
| --- | --- | --- | --- | --- | --- | --- |
| Map | map-insert-offset-0 | 100,000 → 100,001 | 1,214,082 → 1,216,036 (+0.16%) | +1,280 / +1,280 | 1,374,175 → 1,376,079 (+0.14%) | +1,280 / +1,280 |
| Map | map-insert-offset-1 | 100,001 → 100,002 | 790,640 → 791,571 (+0.12%) | +0 / +0 | 876,006 → 876,917 (+0.10%) | +0 / +0 |
| QueueDeque | sequence-drained-reuse | 0 → 1 | 198,228 → 357,941 (+80.57%) | +512 / +0 | 359,643 → 519,278 (+44.39%) | +512 / +0 |
| QueueDeque | sequence-pop-offset-0 | 256 → 255 | 190,554 → 270,815 (+42.12%) | +0 / +0 | 352,524 → 352,780 (+0.07%) | +0 / +0 |
| QueueDeque | sequence-pop-offset-15 | 241 → 240 | 367,344 → 361,773 (-1.52%) | -512 / +0 | 367,895 → 522,863 (+42.12%) | -512 / +0 |
| QueueDeque | sequence-push-offset-0 | 256 → 257 | 350,530 → 350,856 (+0.09%) | +0 / +0 | 512,422 → 512,738 (+0.06%) | +0 / +0 |
| QueueDeque | sequence-push-offset-144 | 400 → 401 | 360,862 → 369,770 (+2.47%) | +512 / +4,096 | 523,718 → 531,754 (+1.53%) | +512 / +4,096 |
| QueueDeque | sequence-push-offset-16 | 272 → 273 | 360,862 → 360,899 (+0.01%) | +512 / +0 | 523,718 → 521,820 (-0.36%) | +512 / +0 |
| QueueDeque | sequence-push-offset-176 | 432 → 433 | 363,092 → 360,899 (-0.60%) | +512 / +0 | 521,665 → 521,820 (+0.03%) | +512 / +0 |
| QueueDeque | sequence-rotate32 | 256 → 256 | 663,852 → 652,494 (-1.71%) | +0 / +0 | 812,868 → 801,684 (-1.38%) | +0 / +0 |

## Single indexed reads across 16 positions

This is a separate exploratory distribution: one call per position, restored from the same populated snapshot, with no per-index warmup. It does not establish repeat-trial variance or cold CPU/OS caches. Original phase labels are preserved in the raw data; the selected candidate Wasm hashes are checked against the accepted final collection cohort. Each complete returned value and unchanged length/allocation are verified. Means and absolute medians describe distributions; median paired changes describe matched locations and can hide redistribution when used alone.

| Placement | Size | Mean body before → after | Median body before → after | Median paired change | Paired change range | Worst sampled index: before → after |
| --- | --- | --- | --- | --- | --- | --- |
| retained | 10,000 | 159,214.1 → 139,509.1 (-12.38%) | 179,014.5 → 139,313.5 | +0.17% | -44.43% … +0.31% | 0: 98,594 → 98,901 |
| stable | 10,000 | 140,050.1 → 140,341.1 (+0.21%) | 139,886.0 → 140,497.0 | +0.22% | -44.38% … +80.12% | 9,000: 100,210 → 180,497 |
| retained | 100,000 | 239,565.2 → 234,852.7 (-1.97%) | 259,788.0 → 220,071.0 | +0.13% | -30.69% … +23.63% | 99,000: 339,788 → 420,071 |
| stable | 100,000 | 155,318.7 → 140,602.2 (-9.48%) | 180,492.0 → 140,771.0 | +0.15% | -44.38% … +0.30% | 99,999: 99,579 → 99,882 |
