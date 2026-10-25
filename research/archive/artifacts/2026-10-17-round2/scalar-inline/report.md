# round2-scalar-inline

**12-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **Standalone inline(always) on safe Store get64 helper against d8635bf; all other round2 candidates absent**. 470-case one-trial ordinary-read screen plus312 three-trial100k Map points; not full qualification Base commit: `d8635bfe951e98561d0b25703155a030d6e7054d`.

The gate has 470 cases and 470 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 470 / 0 / 0 | 470 / 0 / 0 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 657,306 | 657,002 | -304 | 571,841 | 571,537 | -304 |
| map / retained | 100,000 | lookup-hit position median | 388,999 | 388,695 | -304 | 303,364 | 303,060 | -304 |
| map / retained | 100,000 | lookup-miss position median | 351,127 | 350,823 | -304 | 265,492 | 265,188 | -304 |
| map / stable | 100,000 | insert-new position median | 626,980 | 626,676 | -304 | 541,413 | 541,109 | -304 |
| map / stable | 100,000 | lookup-hit position median | 202,454.5 | 202,150.5 | -304 | 116,717.5 | 116,413.5 | -304 |
| map / stable | 100,000 | lookup-miss position median | 204,652 | 204,348 | -304 | 118,915 | 118,611 | -304 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 2,985,162 | 2,984,262 | -900 | 2,899,708 | 2,898,808 | -900 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,468,896 | 3,468,294 | -602 | 3,383,442 | 3,382,840 | -602 |
| map / retained | 100,000 | insert-new-batch32-scatter | 10,722,431 | 10,721,233 | -1,198 | 10,636,977 | 10,635,779 | -1,198 |
| map / retained | 100,000 | insert-new-rank-99999 | 620,489 | 620,185 | -304 | 535,024 | 534,720 | -304 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,007,716 | 1,007,114 | -602 | 922,251 | 921,649 | -602 |
| map / stable | 100,000 | insert-new-batch32-append | 3,503,035 | 3,502,135 | -900 | 3,417,479 | 3,416,579 | -900 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 3,989,708 | 3,989,106 | -602 | 3,904,152 | 3,903,550 | -602 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,282,531 | 10,281,333 | -1,198 | 10,196,975 | 10,195,777 | -1,198 |
| map / stable | 100,000 | insert-new-rank-99999 | 633,298 | 632,994 | -304 | 547,731 | 547,427 | -304 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,102,748 | 1,102,146 | -602 | 1,017,181 | 1,016,579 | -602 |

All point regressions in either interval

No rows regress in either measured interval.

## All gate regressions against baseline in either interval

No rows regress in either measured interval.

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

228 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-round2-scalar-inline/comparison/summary.json) — `a06e32c529325d5a295d33a7ee6a5c9cb63b205b9f39206ccd12b32e6689947a`
- [instructions.csv](../../../../bench/results/2026-10-17-round2-scalar-inline/comparison/instructions.csv) — `25917d07c4d0e77e2be155e8f1d02d4d3d6942f0fb1a25fdc6fb96a9cd9de4a9`
- [population-memory.csv](../../../../bench/results/2026-10-17-round2-scalar-inline/comparison/population-memory.csv) — `2ce55e72f69c7148dc0637b60432c2493ab565f1afd34ab094c5002f6d9ce67d`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-round2-scalar-inline/comparison/journal-cleanup.json) — `50392f5dbfdb87b8853077a3195d64436c2e32bb0334ab3d27c830f30d98091c`
- [plan.json](../../../../bench/results/2026-10-17-round2-scalar-inline/plan.json) — `0a3b4b194d3839f804dd60a449625a45d487b675a1ec192e37239f1f5166da16`
- [execution.json](../../../../bench/results/2026-10-17-round2-scalar-inline/execution.json) — `c1fc35e32b663e0dac3394eb1f04fadba01516e70de5358d6238ab735fa8ee04`
- [candidate-run.json](../../../../bench/results/2026-10-17-round2-scalar-inline/candidate-run.json) — `8c7f0096e391ffdc78a81b31c9ac291f558e3021326cb6cc23cbca52c03ec061`
- [source-manifest.json](../../../../bench/results/2026-10-17-round2-scalar-inline/source-manifest.json) — `d96ecf2caab39c5c3e3be0a1d894201306cace6758c24c7c6b0704598df002c6`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-round2-scalar-inline/compiler-input-audit.json) — `6ad479deb08e4a01a8df57fb947a115a951f071bd41e384a59bfe30cfc0af1c0`
- [candidate.json](../../../../bench/results/2026-10-17-round2-scalar-inline/candidate-inputs/candidate.json) — `0ba451038d52cd71ba8861b6056a97b23c10fe0187e82dd349fd85a93db2665a`
- [points-comparison.json](points-comparison.json) — `565188cde97a5a9c2ad6773578a7b0cd222cd201126744a7b980a669537e1745`
- [api.json](../../../../bench/results/2026-10-17-005041/merged/api.json) — `3728d40d1ebe26763e3862278e0d406470abe1530689836ec342c056bed256bc`
- [results.json](../../2026-10-17-optimized-store/points/new-retained/results.json) — `7c134ed364fb0037f72968e9f557d6a9af96ac45a3e39e4a651262956c902a05`
- [results.json](points/new-retained/results.json) — `490a01f278965f76e685c70698277eabd8bf13b7e1e1bf55cc8d12ef51f35d86`
- [results.json](../../2026-10-17-optimized-store/points/new-stable/results.json) — `290d8a7e49bd72abbb00101eb89500a4b68b8a5afee1a5a2c8ddbd94657edc2d`
- [results.json](points/new-stable/results.json) — `e9059d70a45d1f77346b8f601d1266b7bec0c8048c0e3d995938d25f4c4eda38`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
