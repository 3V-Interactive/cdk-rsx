# prefix-clear

**4-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **standalone**. Bounded Map/Set prefix clear only; Store/SDK/allocator and other Map algorithms unchanged Base commit: `acbb2d7b46bbf7d06575b63801cc26e57fffd836`.

The gate has 304 cases and 304 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 26 / 18 / 260 | 26 / 18 / 260 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 667,714 | 667,714 | 0 | 572,537 | 572,537 | 0 |
| map / retained | 100,000 | lookup-hit position median | 395,563 | 395,563 | 0 | 303,422 | 303,422 | 0 |
| map / retained | 100,000 | lookup-miss position median | 357,691 | 357,691 | 0 | 265,550 | 265,550 | 0 |
| map / stable | 100,000 | insert-new position median | 717,382 | 717,382 | 0 | 621,995 | 621,995 | 0 |
| map / stable | 100,000 | lookup-hit position median | 288,970.5 | 288,970.5 | 0 | 196,371.5 | 196,371.5 | 0 |
| map / stable | 100,000 | lookup-miss position median | 291,168 | 291,168 | 0 | 198,569 | 198,569 | 0 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 3,210,716 | 3,210,716 | 0 | 3,115,550 | 3,115,550 | 0 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,583,277 | 3,583,277 | 0 | 3,488,111 | 3,488,111 | 0 |
| map / retained | 100,000 | insert-new-batch32-scatter | 11,044,213 | 11,044,213 | 0 | 10,949,047 | 10,949,047 | 0 |
| map / retained | 100,000 | insert-new-rank-99999 | 630,897 | 630,897 | 0 | 535,720 | 535,720 | 0 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,095,804 | 1,095,804 | 0 | 1,000,627 | 1,000,627 | 0 |
| map / stable | 100,000 | insert-new-batch32-append | 3,728,702 | 3,728,702 | 0 | 3,633,326 | 3,633,326 | 0 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 4,105,929 | 4,105,929 | 0 | 4,010,553 | 4,010,553 | 0 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,604,180 | 10,604,180 | 0 | 10,508,804 | 10,508,804 | 0 |
| map / stable | 100,000 | insert-new-rank-99999 | 723,700 | 723,700 | 0 | 628,313 | 628,313 | 0 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,270,584 | 1,270,584 | 0 | 1,175,197 | 1,175,197 | 0 |

All point regressions in either interval

No rows regress in either measured interval.

## All gate regressions against baseline in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | pop_last | 547,541 | 547,831 | 290 | 452,055 | 452,345 | 290 |
| map / stable | 100,000 | pop_last | 560,784 | 561,074 | 290 | 464,851 | 465,141 | 290 |
| map / retained | 100,000 | remove_miss_single | 367,218 | 367,255 | 37 | 271,732 | 271,769 | 37 |
| map / stable | 100,000 | remove_miss_single | 300,450 | 300,487 | 37 | 204,517 | 204,554 | 37 |
| map / retained | 100,000 | take_entry_hit_single | 636,767 | 636,931 | 164 | 541,281 | 541,445 | 164 |
| map / stable | 100,000 | take_entry_hit_single | 570,010 | 570,174 | 164 | 474,077 | 474,241 | 164 |
| map / retained | 100,000 | take_entry_miss_single | 367,713 | 367,728 | 15 | 272,227 | 272,242 | 15 |
| map / stable | 100,000 | take_entry_miss_single | 300,945 | 300,960 | 15 | 205,012 | 205,027 | 15 |
| map / retained | 100,000 | take_miss_single | 367,226 | 367,235 | 9 | 271,740 | 271,749 | 9 |
| map / stable | 100,000 | take_miss_single | 300,458 | 300,467 | 9 | 204,525 | 204,534 | 9 |
| set / retained | 100,000 | pop-last-32 | 4,788,940 | 4,799,206 | 10,266 | 4,693,454 | 4,703,720 | 10,266 |
| set / stable | 100,000 | pop-last-32 | 5,382,646 | 5,392,912 | 10,266 | 5,286,713 | 5,296,979 | 10,266 |
| set / retained | 100,000 | remove-miss-32 | 1,230,206 | 1,231,390 | 1,184 | 1,134,865 | 1,136,049 | 1,184 |
| set / stable | 100,000 | remove-miss-32 | 1,652,452 | 1,653,636 | 1,184 | 1,556,653 | 1,557,837 | 1,184 |
| set / retained | 100,000 | take-miss-32 | 1,230,416 | 1,230,960 | 544 | 1,135,075 | 1,135,619 | 544 |
| set / stable | 100,000 | take-miss-32 | 1,652,662 | 1,653,206 | 544 | 1,556,863 | 1,557,407 | 544 |
| set / retained | 100,000 | take-present-32 | 3,665,566 | 3,670,690 | 5,124 | 3,570,225 | 3,575,349 | 5,124 |
| set / stable | 100,000 | take-present-32 | 4,215,129 | 4,220,253 | 5,124 | 4,119,330 | 4,124,454 | 5,124 |

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

76 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-prefix-clear/comparison/summary.json) — `9b0c4001b83c33141b69962ba69cf479e9ad9a2bca693323ec9e9d09f7620c1b`
- [instructions.csv](../../../../bench/results/2026-10-17-prefix-clear/comparison/instructions.csv) — `ced6247a630991b0a47984444d8a290d1cb3246fa1550bd214589e5762dc68ed`
- [population-memory.csv](../../../../bench/results/2026-10-17-prefix-clear/comparison/population-memory.csv) — `64e5165fa7413a8983327227e4870eb42009999914ea4027264ddbff1f8d3aeb`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-prefix-clear/comparison/journal-cleanup.json) — `6753de8161b1f5f10af41168692f52b514f53dd4ebad48b1c4597e6bb9527c99`
- [plan.json](../../../../bench/results/2026-10-17-prefix-clear/plan.json) — `0314283ff8e267713ed5f95290f7ec260aaecfd39bcd3d4a45d356dacc4e9904`
- [execution.json](../../../../bench/results/2026-10-17-prefix-clear/execution.json) — `7b6d24db36f497186de23599ccd1aeb20da72847a7d09a49dd4b076ab45d647c`
- [candidate-run.json](../../../../bench/results/2026-10-17-prefix-clear/candidate-run.json) — `8c8316b7d6ad1c8f33bd3c40af93ad58f0783ace6dea756a3555c48fcf2481f0`
- [source-manifest.json](../../../../bench/results/2026-10-17-prefix-clear/source-manifest.json) — `2f0f1b2ca91888636433575c484ea91b25b619a677aed03a6f7d4119ed87fb2e`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-prefix-clear/compiler-input-audit.json) — `dcb3f6452471c63a329b511fbc70ac4906e1794208efb202930e6ec43f861969`
- [candidate.json](../../../../bench/results/2026-10-17-prefix-clear/candidate-inputs/candidate.json) — `80a6133f3f3858ca442671c0ddb537705790fe9f1835c3d2e18c71a37141debd`
- [points-comparison.json](points-comparison.json) — `785e5f9fad8470d01379380812dc7e8e48a56ec8c7bb579c760533f3e8fcf785`
- [api.json](../../../../bench/results/2026-10-16-234007/merged/api.json) — `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-retained/results.json) — `981d51e763e661c8ec420162c77b81a5022d69a7a66afd4f6bba9e5cf241c815`
- [results.json](points/new-retained/results.json) — `dd300ed700ec4af52d3a37a4038744dde97a558f746048d605ac4e84fc777438`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-stable/results.json) — `332b05bc23df136599b2b610c879fa2e75591f4093ce5f34cbbd6b30ac5a1e59`
- [results.json](points/new-stable/results.json) — `d6262d703eb587028dcd182607dae84b860117aa5669de20badbcc903e895daa`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
