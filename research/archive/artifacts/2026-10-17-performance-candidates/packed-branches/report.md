# packed-branches

**10-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **standalone**. Packed branch decode/mutation/serialization only; Store/SDK/allocator/prefix clear/pool unchanged Base commit: `acbb2d7b46bbf7d06575b63801cc26e57fffd836`.

The gate has 548 cases and 548 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 234 / 10 / 304 | 234 / 10 / 304 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 667,714 | 667,690 | -24 | 572,537 | 572,513 | -24 |
| map / retained | 100,000 | lookup-hit position median | 395,563 | 395,563 | 0 | 303,422 | 303,422 | 0 |
| map / retained | 100,000 | lookup-miss position median | 357,691 | 357,691 | 0 | 265,550 | 265,550 | 0 |
| map / stable | 100,000 | insert-new position median | 717,382 | 717,358 | -24 | 621,995 | 621,971 | -24 |
| map / stable | 100,000 | lookup-hit position median | 288,970.5 | 288,970.5 | 0 | 196,371.5 | 196,371.5 | 0 |
| map / stable | 100,000 | lookup-miss position median | 291,168 | 291,168 | 0 | 198,569 | 198,569 | 0 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 3,210,716 | 2,998,207 | -212,509 | 3,115,550 | 2,903,041 | -212,509 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,583,277 | 3,477,631 | -105,646 | 3,488,111 | 3,382,465 | -105,646 |
| map / retained | 100,000 | insert-new-batch32-scatter | 11,044,213 | 10,735,656 | -308,557 | 10,949,047 | 10,640,490 | -308,557 |
| map / retained | 100,000 | insert-new-rank-99999 | 630,897 | 630,873 | -24 | 535,720 | 535,696 | -24 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,095,804 | 1,018,280 | -77,524 | 1,000,627 | 923,103 | -77,524 |
| map / stable | 100,000 | insert-new-batch32-append | 3,728,702 | 3,516,369 | -212,333 | 3,633,326 | 3,420,993 | -212,333 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 4,105,929 | 4,000,371 | -105,558 | 4,010,553 | 3,904,995 | -105,558 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,604,180 | 10,295,887 | -308,293 | 10,508,804 | 10,200,511 | -308,293 |
| map / stable | 100,000 | insert-new-rank-99999 | 723,700 | 723,676 | -24 | 628,313 | 628,289 | -24 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,270,584 | 1,193,148 | -77,436 | 1,175,197 | 1,097,761 | -77,436 |

All point regressions in either interval

No rows regress in either measured interval.

## All gate regressions against baseline in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 10,000 | edit_miss_single | 369,957 | 369,961 | 4 | 274,471 | 274,475 | 4 |
| map / stable | 10,000 | edit_miss_single | 303,189 | 303,193 | 4 | 207,256 | 207,260 | 4 |
| map / retained | 10,000 | take_hit_single | 621,224 | 621,226 | 2 | 525,738 | 525,740 | 2 |
| map / stable | 10,000 | take_hit_single | 554,467 | 554,469 | 2 | 458,534 | 458,536 | 2 |
| map / retained | 10,000 | take_miss_single | 370,223 | 370,227 | 4 | 274,737 | 274,741 | 4 |
| map / stable | 10,000 | take_miss_single | 303,455 | 303,459 | 4 | 207,522 | 207,526 | 4 |
| set / retained | 100 | iter-reverse-from-75pct-32 | 140,916 | 140,991 | 75 | 48,597 | 48,672 | 75 |
| set / stable | 100 | iter-reverse-from-75pct-32 | 231,455 | 231,530 | 75 | 138,678 | 138,753 | 75 |
| set / retained | 100 | try-next-reverse-prefix-32 | 135,122 | 135,149 | 27 | 42,803 | 42,830 | 27 |
| set / stable | 100 | try-next-reverse-prefix-32 | 225,661 | 225,688 | 27 | 132,884 | 132,911 | 27 |

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

190 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-packed-branches/comparison/summary.json) — `520a3b4c410fe3315846603f3cfa27230d194e649ea54afa2d198ec635291ae2`
- [instructions.csv](../../../../bench/results/2026-10-17-packed-branches/comparison/instructions.csv) — `dd596750c098404fb0cde99a7c884fde92e774116d803ba0626b63a042b38bb9`
- [population-memory.csv](../../../../bench/results/2026-10-17-packed-branches/comparison/population-memory.csv) — `17b55b31a7c509ae7c345a1840dd6f89678ece176c8214623428a8f725856013`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-packed-branches/comparison/journal-cleanup.json) — `296afb72bdd76d6dea89ad5d70c9ad6354c8f80a5e054b92e27eeeb0861fa6f5`
- [plan.json](../../../../bench/results/2026-10-17-packed-branches/plan.json) — `b915981d018ac01129e4c5609b470a4b33f5c53069060efd4693b417976733c3`
- [execution.json](../../../../bench/results/2026-10-17-packed-branches/execution.json) — `2cc970a8ab75179204a533b4bd339760757cfd7f5e9bc708912bc50f0aded749`
- [candidate-run.json](../../../../bench/results/2026-10-17-packed-branches/candidate-run.json) — `cc3c8e60be4d777cec86bd6ebfda27caffa67aea6d12e7f01b510fdc65b88b17`
- [source-manifest.json](../../../../bench/results/2026-10-17-packed-branches/source-manifest.json) — `80439e30b85a5e758ca3804d55be163f3ac2e9466dbea85191c50000a162b5d9`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-packed-branches/compiler-input-audit.json) — `a16db317c000040fda2fad2cd857cbf95b14b0199d7231e8fff42ee5e7acb2f4`
- [candidate.json](../../../../bench/results/2026-10-17-packed-branches/candidate-inputs/candidate.json) — `a6c8efe4cc80fa676287adf19b35f314d43991ff64da1bb8cca8b63f01a7a8e5`
- [points-comparison.json](points-comparison.json) — `eb26c488d61f1c2d2e3cd163cd1d131210c83d44b18a80c399d5e7236244804d`
- [api.json](../../../../bench/results/2026-10-16-234007/merged/api.json) — `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-retained/results.json) — `981d51e763e661c8ec420162c77b81a5022d69a7a66afd4f6bba9e5cf241c815`
- [results.json](points/new-retained/results.json) — `cf40ca90102e4995c891c09248f8d388fa5443b3143aa3969431f937c5d5b972`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-stable/results.json) — `332b05bc23df136599b2b610c879fa2e75591f4093ce5f34cbbd6b30ac5a1e59`
- [results.json](points/new-stable/results.json) — `2fbe52202e408d211a01ddfda23aacaafcaa334146d684bb4dfd109090465d83`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
