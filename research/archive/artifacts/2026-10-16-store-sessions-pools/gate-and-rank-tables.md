# Allocation-boundary and read-position diagnostics

## Same logical mutation gates on both Stores

Six cases are the union of logical prefixes discovered within the bounded 128-step search across all four binaries; two additional cases explicitly test rotation and reuse after draining. Every binary replays every case. Body values are medians of three restored trials. Byte changes are net physical allocated-space changes, not allocator traffic or proof of a private B-tree split. A zero change may include slot allocation/reuse or equal allocation/free totals. Queue shares the Deque FIFO engine; roots contain both the Map and sequence.

The bounded sequence discovery found only unchanged net live allocation in the final Store. It did not observe new pool backing or high-water growth, so these single-operation cases do not qualify a fresh slab allocation or an IC `memory.grow` worst case. Large builds cross allocation boundaries in aggregate; native pool tests separately qualify allocator correctness.

| Structure | Logical case | Length before → after | Retained body before → after | Retained net bytes: before / after | Stable body before → after | Stable net bytes: before / after |
| --- | --- | --- | --- | --- | --- | --- |
| Map | map-insert-offset-0 | 100,000 → 100,001 | 1,214,082 → 1,216,036 (+0.16%) | +1,280 / +1,280 | 1,374,175 → 1,376,079 (+0.14%) | +1,280 / +1,280 |
| Map | map-insert-offset-1 | 100,001 → 100,002 | 790,640 → 791,571 (+0.12%) | +0 / +0 | 876,006 → 876,917 (+0.10%) | +0 / +0 |
| QueueDeque | sequence-drained-reuse | 0 → 1 | 198,228 → 361,259 (+82.24%) | +512 / +0 | 359,643 → 522,407 (+45.26%) | +512 / +0 |
| QueueDeque | sequence-pop-offset-0 | 256 → 255 | 190,554 → 270,815 (+42.12%) | +0 / +0 | 352,524 → 352,780 (+0.07%) | +0 / +0 |
| QueueDeque | sequence-pop-offset-15 | 241 → 240 | 367,344 → 361,783 (-1.51%) | -512 / +0 | 367,895 → 522,873 (+42.13%) | -512 / +0 |
| QueueDeque | sequence-push-offset-0 | 256 → 257 | 350,530 → 350,856 (+0.09%) | +0 / +0 | 512,422 → 512,738 (+0.06%) | +0 / +0 |
| QueueDeque | sequence-push-offset-16 | 272 → 273 | 360,862 → 364,217 (+0.93%) | +512 / +0 | 523,718 → 524,949 (+0.24%) | +512 / +0 |
| QueueDeque | sequence-rotate32 | 256 → 256 | 663,852 → 655,822 (-1.21%) | +0 / +0 | 812,868 → 804,823 (-0.99%) | +0 / +0 |

## Single indexed reads across 16 positions

This is a separate exploratory distribution: one call per position, restored from the same populated snapshot, with no per-index warmup. It does not establish repeat-trial variance or cold CPU/OS caches. The source file retains its pilot label, but its candidate Wasm hashes are checked against the accepted final collection cohort. Each complete returned value and unchanged length/allocation are verified. Means and absolute medians describe distributions; median paired changes describe matched locations and can hide redistribution when used alone.

| Placement | Size | Mean body before → after | Median body before → after | Median paired change | Paired change range | Worst sampled index: before → after |
| --- | --- | --- | --- | --- | --- | --- |
| retained | 10,000 | 159,214.1 → 139,509.1 (-12.38%) | 179,014.5 → 139,313.5 | +0.17% | -44.43% … +0.31% | 0: 98,594 → 98,901 |
| stable | 10,000 | 140,050.1 → 160,341.1 (+14.49%) | 139,886.0 → 180,497.0 | +0.23% | -44.38% … +80.12% | 2,500: 100,210 → 180,497 |
| retained | 100,000 | 239,565.2 → 239,852.7 (+0.12%) | 259,788.0 → 180,071.0 | +0.16% | -30.69% … +30.90% | 50,000: 259,788 → 340,071 |
| stable | 100,000 | 155,318.7 → 145,602.2 (-6.26%) | 180,492.0 → 180,771.0 | +0.15% | -44.38% … +79.89% | 4,095: 100,492 → 180,771 |
