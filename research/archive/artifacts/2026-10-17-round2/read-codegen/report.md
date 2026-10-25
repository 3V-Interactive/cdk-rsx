# round2-read-codegen

**12-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **Standalone two helper inline(always) attributes against d8635bf; no other runtime changes**. 470-case one-trial ordinary-read screen plus312 three-trial100k Map points; not full qualification Base commit: `d8635bfe951e98561d0b25703155a030d6e7054d`.

The gate has 470 cases and 470 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 396 / 0 / 74 | 396 / 0 / 74 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 657,306 | 657,132 | -174 | 571,841 | 571,667 | -174 |
| map / retained | 100,000 | lookup-hit position median | 388,999 | 388,825 | -174 | 303,364 | 303,190 | -174 |
| map / retained | 100,000 | lookup-miss position median | 351,127 | 350,953 | -174 | 265,492 | 265,318 | -174 |
| map / stable | 100,000 | insert-new position median | 626,980 | 626,676 | -304 | 541,413 | 541,109 | -304 |
| map / stable | 100,000 | lookup-hit position median | 202,454.5 | 202,150.5 | -304 | 116,717.5 | 116,413.5 | -304 |
| map / stable | 100,000 | lookup-miss position median | 204,652 | 204,348 | -304 | 118,915 | 118,611 | -304 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 2,985,162 | 2,984,640 | -522 | 2,899,708 | 2,899,186 | -522 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,468,896 | 3,468,548 | -348 | 3,383,442 | 3,383,094 | -348 |
| map / retained | 100,000 | insert-new-batch32-scatter | 10,722,431 | 10,721,735 | -696 | 10,636,977 | 10,636,281 | -696 |
| map / retained | 100,000 | insert-new-rank-99999 | 620,489 | 620,315 | -174 | 535,024 | 534,850 | -174 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,007,716 | 1,007,368 | -348 | 922,251 | 921,903 | -348 |
| map / stable | 100,000 | insert-new-batch32-append | 3,503,035 | 3,502,383 | -652 | 3,417,479 | 3,416,827 | -652 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 3,989,708 | 3,989,230 | -478 | 3,904,152 | 3,903,674 | -478 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,282,531 | 10,281,705 | -826 | 10,196,975 | 10,196,149 | -826 |
| map / stable | 100,000 | insert-new-rank-99999 | 633,298 | 632,994 | -304 | 547,731 | 547,427 | -304 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,102,748 | 1,102,270 | -478 | 1,017,181 | 1,016,703 | -478 |

All point regressions in either interval

No rows regress in either measured interval.

## All gate regressions against baseline in either interval

No rows regress in either measured interval.

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

228 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-round2-read-codegen/comparison/summary.json) — `6a714ee5f9ad7bad24990a5cdbf959273a0283f10d48ec6844608f9da06016a5`
- [instructions.csv](../../../../bench/results/2026-10-17-round2-read-codegen/comparison/instructions.csv) — `77a500af38c38ab51ae6b7789c1ecf4635469fbc5445c08b774b098e34012172`
- [population-memory.csv](../../../../bench/results/2026-10-17-round2-read-codegen/comparison/population-memory.csv) — `2ce55e72f69c7148dc0637b60432c2493ab565f1afd34ab094c5002f6d9ce67d`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-round2-read-codegen/comparison/journal-cleanup.json) — `6ae9d92460a6042c796d3cf6f44e30e86fbc36fc5bfe2ad44c3c29acd9ef60dd`
- [plan.json](../../../../bench/results/2026-10-17-round2-read-codegen/plan.json) — `3a23311d767ce8be2c2a51408d64b58df94811a62f2b400aab21e725aa719a7f`
- [execution.json](../../../../bench/results/2026-10-17-round2-read-codegen/execution.json) — `478bede9d1424c4352d39c244248c302acf5524b5514198262227ba3373f5d53`
- [candidate-run.json](../../../../bench/results/2026-10-17-round2-read-codegen/candidate-run.json) — `5181921c0bafcee94f9989baad418e1d82d0233c2fdd5adbbdd23487ff39551e`
- [source-manifest.json](../../../../bench/results/2026-10-17-round2-read-codegen/source-manifest.json) — `957d0d0e0b3ca2f8f03aaf3eca07ae5ac9be5747ca94b13ad57ba3a7864cd0c8`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-round2-read-codegen/compiler-input-audit.json) — `f89dc4f6cbf7e59f18149fab87dde463b507c1d28cebae72d248d07859f98fb2`
- [candidate.json](../../../../bench/results/2026-10-17-round2-read-codegen/candidate-inputs/candidate.json) — `a8406936a3d0c5f32952d3830ce0a64388d4eed5cd107594c324655eae5f2826`
- [points-comparison.json](points-comparison.json) — `0831f23d148bbfda02fa1eb73d3998056014cb7afe7b52844ac189bccdfc8e16`
- [api.json](../../../../bench/results/2026-10-17-005041/merged/api.json) — `3728d40d1ebe26763e3862278e0d406470abe1530689836ec342c056bed256bc`
- [results.json](../../2026-10-17-optimized-store/points/new-retained/results.json) — `7c134ed364fb0037f72968e9f557d6a9af96ac45a3e39e4a651262956c902a05`
- [results.json](points/new-retained/results.json) — `85a18ca88e99de622ce0a6e9de144938b21fe1b2f0849d39a1f67fc34a70f149`
- [results.json](../../2026-10-17-optimized-store/points/new-stable/results.json) — `290d8a7e49bd72abbb00101eb89500a4b68b8a5afee1a5a2c8ddbd94657edc2d`
- [results.json](points/new-stable/results.json) — `7903d3284f67aeeac2244697f28dc2ab714a25f69f5e75c3d0bff24da0d15d46`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
