# cached-store

**18-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **standalone**. SDK cached Store only; allocator and Map implementations unchanged Base commit: `acbb2d7b46bbf7d06575b63801cc26e57fffd836`.

The gate has 758 cases and 758 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 758 / 0 / 0 | 0 / 0 / 758 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 667,714 | 660,404 | -7,310 | 572,537 | 572,537 | 0 |
| map / retained | 100,000 | lookup-hit position median | 395,563 | 391,569 | -3,994 | 303,422 | 303,422 | 0 |
| map / retained | 100,000 | lookup-miss position median | 357,691 | 353,697 | -3,994 | 265,550 | 265,550 | 0 |
| map / stable | 100,000 | insert-new position median | 717,382 | 709,964 | -7,418 | 621,995 | 621,995 | 0 |
| map / stable | 100,000 | lookup-hit position median | 288,970.5 | 284,868.5 | -4,102 | 196,371.5 | 196,371.5 | 0 |
| map / stable | 100,000 | lookup-miss position median | 291,168 | 287,066 | -4,102 | 198,569 | 198,569 | 0 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 3,210,716 | 3,203,406 | -7,310 | 3,115,550 | 3,115,550 | 0 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,583,277 | 3,575,967 | -7,310 | 3,488,111 | 3,488,111 | 0 |
| map / retained | 100,000 | insert-new-batch32-scatter | 11,044,213 | 11,036,903 | -7,310 | 10,949,047 | 10,949,047 | 0 |
| map / retained | 100,000 | insert-new-rank-99999 | 630,897 | 623,587 | -7,310 | 535,720 | 535,720 | 0 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,095,804 | 1,088,494 | -7,310 | 1,000,627 | 1,000,627 | 0 |
| map / stable | 100,000 | insert-new-batch32-append | 3,728,702 | 3,721,284 | -7,418 | 3,633,326 | 3,633,326 | 0 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 4,105,929 | 4,098,511 | -7,418 | 4,010,553 | 4,010,553 | 0 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,604,180 | 10,596,762 | -7,418 | 10,508,804 | 10,508,804 | 0 |
| map / stable | 100,000 | insert-new-rank-99999 | 723,700 | 716,282 | -7,418 | 628,313 | 628,313 | 0 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,270,584 | 1,263,166 | -7,418 | 1,175,197 | 1,175,197 | 0 |

All point regressions in either interval

No rows regress in either measured interval.

## All gate regressions against baseline in either interval

No rows regress in either measured interval.

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

342 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-cached-store/comparison/summary.json) — `1f1955e242b740a9add0a80dbc6c5ad1468a04efb61abea20b0163b18ccf8a7b`
- [instructions.csv](../../../../bench/results/2026-10-17-cached-store/comparison/instructions.csv) — `ca1dccaf1a2582c8d422edc34a4f39943b350fbdba9698f10511c46df8fb0bdb`
- [population-memory.csv](../../../../bench/results/2026-10-17-cached-store/comparison/population-memory.csv) — `7379f4f20e6153263a6f72dd0f4d9b6fc5f41cea3ceb16950a8bca21b0d686b7`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-cached-store/comparison/journal-cleanup.json) — `e1765d4dee83ca3beaefd4edd53fdaf76002434610a1eef177a5f098e593d1c7`
- [plan.json](../../../../bench/results/2026-10-17-cached-store/plan.json) — `c63f0b65f8fad0da6d44775169df10e40db9886d43b967583ce468df77e11bb4`
- [execution.json](../../../../bench/results/2026-10-17-cached-store/execution.json) — `32a9a58d58f3bc4c2535fa241433d32767ed6e6aaaffc5777030391a4e1ee692`
- [candidate-run.json](../../../../bench/results/2026-10-17-cached-store/candidate-run.json) — `568887e7bb7a89ebbbff06624604078fae8e341080e2ecd16e96ee58d2c8bce7`
- [source-manifest.json](../../../../bench/results/2026-10-17-cached-store/source-manifest.json) — `738a48e80243dcdc55406b8c71a8d36d94cad2d45eefe3dd862bef115eb08ee5`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-cached-store/compiler-input-audit.json) — `32fa923eff96c58954ce6922aafd6ff434807779f7f6f92ae6d119b1e3859066`
- [candidate.json](../../../../bench/results/2026-10-17-cached-store/candidate-inputs/candidate.json) — `de22190abbe3d3007db99318f5d1bf31e41f11a74ff95e4ffd53c9097c76183d`
- [points-comparison.json](points-comparison.json) — `d48ce6bf0e202420b71c1e55f1f1d5d9a4ffe42e0776135309a77b6e9c632147`
- [api.json](../../../../bench/results/2026-10-16-234007/merged/api.json) — `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-retained/results.json) — `981d51e763e661c8ec420162c77b81a5022d69a7a66afd4f6bba9e5cf241c815`
- [results.json](points/new-retained/results.json) — `cc928243b750dbbe4479f9bc4701559ba8e60708f07ea367f922b338bab3e418`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-stable/results.json) — `332b05bc23df136599b2b610c879fa2e75591f4093ce5f34cbbd6b30ac5a1e59`
- [results.json](points/new-stable/results.json) — `3585739ff72f81d5e2200b4a4b37a7569fa681063d3c16e55c430f4d4323d009`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
